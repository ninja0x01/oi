//! TLS-required SMTP delivery for account verification.

use std::{future::Future, pin::Pin, time::Duration};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};

pub struct DeliveryError;

pub trait VerificationEmailSender: Send + Sync {
    fn send_verification<'a>(
        &'a self,
        recipient: &'a str,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeliveryError>> + Send + 'a>>;
}

pub struct SmtpVerificationSender {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    sender: Mailbox,
}

impl SmtpVerificationSender {
    pub fn from_env() -> Result<Option<Self>, &'static str> {
        let host = configured_value("OI_SMTP_HOST");
        let username = configured_value("OI_SMTP_USERNAME");
        let password = configured_value("OI_SMTP_PASSWORD");
        let sender = configured_value("OI_SMTP_FROM");
        let pepper = configured_value("OI_OTP_PEPPER");
        let values = [&host, &username, &password, &sender, &pepper];

        if values.iter().all(|value| value.is_none()) {
            return Ok(None);
        }
        if values.iter().any(|value| value.is_none()) {
            return Err("incomplete identity delivery configuration");
        }

        let host = host.expect("validated SMTP host");
        let username = username.expect("validated SMTP username");
        let password = password.expect("validated SMTP password");
        let sender = sender
            .expect("validated sender")
            .parse::<Mailbox>()
            .map_err(|_| "invalid configured sender address")?;
        let pepper = pepper.expect("validated OTP pepper");
        if decode_pepper(&pepper).is_none() {
            return Err("OTP pepper must be at least 32 bytes of hexadecimal data");
        }

        let port = configured_value("OI_SMTP_PORT")
            .map(|value| value.parse::<u16>())
            .transpose()
            .map_err(|_| "invalid SMTP port")?
            .unwrap_or(587);
        if host.trim().is_empty() || username.is_empty() || password.is_empty() || port == 0 {
            return Err("invalid SMTP configuration");
        }

        let transport = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)
            .map_err(|_| "invalid SMTP relay host")?
            .port(port)
            .credentials(Credentials::new(username, password))
            .timeout(Some(Duration::from_secs(10)))
            .build();

        Ok(Some(Self { transport, sender }))
    }
}

fn configured_value(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

pub fn decode_pepper(encoded: &str) -> Option<Vec<u8>> {
    if encoded.len() < 64 || !encoded.len().is_multiple_of(2) || !encoded.is_ascii() {
        return None;
    }
    let bytes = encoded.as_bytes();
    let (pairs, remainder) = bytes.as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    let mut decoded = Vec::with_capacity(bytes.len() / 2);
    for pair in pairs {
        let high = (pair[0] as char).to_digit(16)? as u8;
        let low = (pair[1] as char).to_digit(16)? as u8;
        decoded.push((high << 4) | low);
    }
    Some(decoded)
}

impl VerificationEmailSender for SmtpVerificationSender {
    fn send_verification<'a>(
        &'a self,
        recipient: &'a str,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeliveryError>> + Send + 'a>> {
        Box::pin(async move {
            let recipient = recipient.parse().map_err(|_| DeliveryError)?;
            let email = Message::builder()
                .from(self.sender.clone())
                .to(recipient)
                .subject("Your OI verification code")
                .header(ContentType::TEXT_PLAIN)
                .body(format!(
                    "Your OI verification code is {code}. It expires in 10 minutes. If you did not request this, you can ignore this email."
                ))
                .map_err(|_| DeliveryError)?;
            self.transport
                .send(email)
                .await
                .map_err(|_| DeliveryError)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::decode_pepper;

    #[test]
    fn otp_pepper_requires_at_least_32_bytes_of_hex() {
        assert_eq!(decode_pepper(&"ab".repeat(32)), Some(vec![0xab; 32]));
        assert!(decode_pepper(&"ab".repeat(31)).is_none());
        assert!(decode_pepper(&format!("{}xz", "ab".repeat(31))).is_none());
        assert!(decode_pepper(&format!("{}a", "ab".repeat(31))).is_none());
    }
}
