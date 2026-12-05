fn main() -> Result<(), serde_json::Error> {
    println!("{}", oi_api::identity_openapi().to_pretty_json()?);
    Ok(())
}
