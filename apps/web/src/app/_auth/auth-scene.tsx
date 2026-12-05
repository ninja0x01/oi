"use client";

import { type ReactNode, useEffect, useRef } from "react";
import { brand } from "../../../../../packages/design-tokens/src/tokens";
import { BrandHome, brandArtwork } from "../_brand/brand-mark";
import styles from "./auth-scene.module.css";

const width = 264;
const height = 212;
const animationDuration = 1_850;

type Particle = {
  x: number;
  y: number;
  startX: number;
  startY: number;
  delay: number;
  opacity: number;
  strokeWidth: number;
  length: number;
  angle: number;
};

function ParticleMark() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const context = canvas?.getContext("2d");
    if (!canvas || !context) return;

    const source = new window.Image();
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    let frame = 0;
    let drawSettled: (() => void) | undefined;

    function settleOnPreferenceChange() {
      if (!reducedMotion.matches) return;
      window.cancelAnimationFrame(frame);
      drawSettled?.();
    }

    source.onload = () => {
      const mask = document.createElement("canvas");
      mask.width = width;
      mask.height = height;
      const pixels = mask.getContext("2d");
      if (!pixels) return;
      pixels.drawImage(source, 720, 630, 560, 680, 57, 14, 150, 182);
      const { data } = pixels.getImageData(0, 0, width, height);

      const scale = Math.min(window.devicePixelRatio || 1, 3);
      canvas.width = width * scale;
      canvas.height = height * scale;
      context.scale(scale, scale);
      context.lineCap = "round";
      context.strokeStyle = brand.cobalt;

      // The same seed keeps the logo's texture consistent between screens.
      let seed = 56131;
      function random() {
        seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
        return seed / 4294967296;
      }

      const particles: Particle[] = [];
      for (let index = 0; index < 2600; index++) {
        const x = 46 + random() * 172;
        const y = 11 + random() * 190;
        const pixel = (Math.floor(y) * width + Math.floor(x)) * 4;
        const solid = data[pixel + 2] - data[pixel] > 75;
        if (!solid && random() >= 0.04) continue;

        particles.push({
          x,
          y,
          startX: 8 + random() * (width - 16),
          startY: 8 + random() * (height - 16),
          delay: random() * 0.44,
          angle: random() * Math.PI * 2,
          length: 0.7 + random() * (solid ? 3.4 : 2.5),
          opacity: solid ? 0.55 + random() * 0.45 : 0.09 + random() * 0.18,
          strokeWidth: 0.7 + random() * 0.85,
        });
      }

      function draw(time: number) {
        if (!context) return;
        context.clearRect(0, 0, width, height);
        for (const particle of particles) {
          const progress = Math.max(0, (time - particle.delay) / (1 - particle.delay));
          const remaining = (1 - progress) ** 3;
          const x = particle.x + (particle.startX - particle.x) * remaining;
          const y = particle.y + (particle.startY - particle.y) * remaining;
          const angle = particle.angle + remaining * 2;
          context.globalAlpha = particle.opacity * (1 - 0.78 * remaining);
          context.lineWidth = particle.strokeWidth;
          context.beginPath();
          context.moveTo(x, y);
          context.lineTo(x + Math.cos(angle) * particle.length, y + Math.sin(angle) * particle.length);
          context.stroke();
        }
      }

      drawSettled = () => draw(1);
      if (reducedMotion.matches) {
        drawSettled();
        return;
      }

      let started: number | undefined;
      function animate(timestamp: number) {
        started ??= timestamp;
        const time = Math.min((timestamp - started) / animationDuration, 1);
        draw(time);
        if (time < 1) frame = window.requestAnimationFrame(animate);
      }
      frame = window.requestAnimationFrame(animate);
    };
    reducedMotion.addEventListener("change", settleOnPreferenceChange);
    source.src = brandArtwork.src;
    return () => {
      source.onload = null;
      window.cancelAnimationFrame(frame);
      reducedMotion.removeEventListener("change", settleOnPreferenceChange);
    };
  }, []);

  return <canvas ref={canvasRef} className={styles.particles} width={width} height={height} aria-hidden="true" />;
}

export function AuthScene({
  welcome = false,
  title,
  description,
  children,
}: {
  welcome?: boolean;
  title: string;
  description?: string;
  children: ReactNode;
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  const previousTitle = useRef(title);

  useEffect(() => {
    if (previousTitle.current !== title) heading.current?.focus();
    previousTitle.current = title;
  }, [title]);

  return (
    <main className={styles.screen}>
      <div className={`${styles.frame} ${welcome ? styles.welcome : styles.details}`}>
        <BrandHome badge />
        <div className={styles.visual}><ParticleMark /></div>
        <section className={styles.content} aria-labelledby="auth-heading">
          <h1 id="auth-heading" ref={heading} tabIndex={-1}>{title}</h1>
          {description && <p className={styles.description}>{description}</p>}
          {children}
        </section>
      </div>
    </main>
  );
}
