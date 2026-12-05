"use client";

import { type ReactNode, useEffect, useRef } from "react";
import { BrandHome, brandArtwork } from "../_brand/brand-mark";
import styles from "./auth-scene.module.css";

const width = 264;
const height = 212;

function ParticleMark() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const context = canvas?.getContext("2d");
    if (!canvas || !context) return;
    const source = new window.Image();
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

      // The same seed keeps the logo's texture consistent between screens.
      let seed = 56131;
      function random() {
        seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
        return seed / 4294967296;
      }

      for (let index = 0; index < 2600; index++) {
        const x = 46 + random() * 172;
        const y = 11 + random() * 190;
        const pixel = (Math.floor(y) * width + Math.floor(x)) * 4;
        const solid = data[pixel + 2] - data[pixel] > 75;
        if (!solid && random() >= 0.04) continue;

        const angle = random() * Math.PI * 2;
        const length = 0.7 + random() * (solid ? 3.4 : 2.5);
        const opacity = solid ? 0.38 + random() * 0.62 : 0.13 + random() * 0.26;
        const light = solid && random() > 0.31;
        context.strokeStyle = `rgba(${light ? "237, 236, 232" : "106, 166, 255"}, ${opacity})`;
        context.lineWidth = 0.7 + random() * 0.85;
        context.beginPath();
        context.moveTo(x, y);
        context.lineTo(x + Math.cos(angle) * length, y + Math.sin(angle) * length);
        context.stroke();
      }
    };
    source.src = brandArtwork.src;
    return () => { source.onload = null; };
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
