import React from "react";
import { ImageResponse } from "next/og";
import { siteIdentity } from "@/data/site";

export const OG_IMAGE_SIZE = { width: 1200, height: 630 } as const;

export interface OgHighlightCard {
  label: string;
  body: string;
  meta?: string;
}

export interface OgCardSpec {
  eyebrow: string;
  title: string;
  subtitle: string;
  highlights: OgHighlightCard[];
  footerNote: string;
  routePath: string;
  accentColor?: string;
}

/**
 * Shared 1200x630 Open Graph preview card renderer matching the portfolio's
 * dark engineering aesthetic (see app/recruiter/opengraph-image.tsx).
 * Every container sets `display: "flex"` explicitly for Satori compatibility.
 */
export function renderPortfolioOgCard({
  eyebrow,
  title,
  subtitle,
  highlights,
  footerNote,
  routePath,
  accentColor = "#ff8000",
}: OgCardSpec): ImageResponse {
  const titleFontSize = title.length > 28 ? 50 : title.length > 20 ? 58 : 66;
  const cardBodyFontSize = highlights.length >= 3 ? 20 : 23;

  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          background: "#0e0e13",
          color: "#f4f4f5",
          padding: "52px 64px",
          fontFamily: "sans-serif",
          borderTop: `6px solid ${accentColor}`,
        }}
      >
        <div style={{ display: "flex", flexDirection: "column" }}>
          <div style={{ display: "flex", fontSize: 21, letterSpacing: 5, color: "#9ca3af" }}>
            {eyebrow}
          </div>
          <div
            style={{
              display: "flex",
              fontSize: titleFontSize,
              fontWeight: 700,
              lineHeight: 1.12,
              marginTop: 16,
            }}
          >
            {title}
          </div>
          <div style={{ display: "flex", fontSize: 26, color: accentColor, marginTop: 12 }}>
            {subtitle}
          </div>
        </div>

        <div style={{ display: "flex", gap: 20 }}>
          {highlights.slice(0, 3).map((card, index) => (
            <div
              key={`${card.label}-${index}`}
              style={{
                display: "flex",
                flexDirection: "column",
                justifyContent: "space-between",
                flex: 1,
                background: "#15161c",
                border: "2px solid #2a2b33",
                padding: "22px 24px",
              }}
            >
              <div style={{ display: "flex", flexDirection: "column" }}>
                <div style={{ display: "flex", fontSize: 18, letterSpacing: 3, color: "#34d399" }}>
                  {card.label}
                </div>
                <div style={{ display: "flex", fontSize: cardBodyFontSize, lineHeight: 1.34, marginTop: 12 }}>
                  {card.body}
                </div>
              </div>
              {card.meta ? (
                <div style={{ display: "flex", fontSize: 18, color: "#9ca3af", marginTop: 14 }}>
                  {card.meta}
                </div>
              ) : null}
            </div>
          ))}
        </div>

        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            gap: 24,
            fontSize: 18,
            color: "#9ca3af",
            borderTop: "2px solid #2a2b33",
            paddingTop: 18,
          }}
        >
          <div style={{ display: "flex" }}>
            {siteIdentity.name} · {footerNote}
          </div>
          <div style={{ display: "flex", color: accentColor, flexShrink: 0 }}>
            asish-engineering-world.vercel.app{routePath}
          </div>
        </div>
      </div>
    ),
    OG_IMAGE_SIZE
  );
}
