import { ImageResponse } from "next/og";
import { roleResumes } from "@/data/roleResumes";
import { siteIdentity } from "@/data/site";

/**
 * Link preview for /recruiter. Text comes from the same data modules as the
 * page, so the card cannot claim something the page does not show.
 */
export const alt = `${siteIdentity.name} — recruiter dossier with two role-targeted resumes`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function RecruiterOpenGraphImage() {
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
          padding: "56px 64px",
          fontFamily: "sans-serif",
        }}
      >
        <div style={{ display: "flex", flexDirection: "column" }}>
          <div style={{ display: "flex", fontSize: 22, letterSpacing: 6, color: "#9ca3af" }}>
            RECRUITER DOSSIER · 30 TO 60 SECOND READ
          </div>
          <div style={{ display: "flex", fontSize: 68, fontWeight: 700, marginTop: 18 }}>
            {siteIdentity.name}
          </div>
          <div style={{ display: "flex", fontSize: 26, color: "#ff8000", marginTop: 10 }}>
            Motorsport software engineer · AI/ML engineer
          </div>
        </div>

        <div style={{ display: "flex", gap: 24 }}>
          {roleResumes.map((resume) => (
            <div
              key={resume.id}
              style={{
                display: "flex",
                flexDirection: "column",
                flex: 1,
                background: "#15161c",
                border: "2px solid #2a2b33",
                padding: "26px 28px",
              }}
            >
              <div style={{ display: "flex", fontSize: 20, letterSpacing: 3, color: "#34d399" }}>
                {resume.shortLabel}
              </div>
              <div style={{ display: "flex", fontSize: 27, lineHeight: 1.3, marginTop: 14 }}>
                {resume.roleTarget}
              </div>
              <div style={{ display: "flex", fontSize: 20, color: "#9ca3af", marginTop: 14 }}>
                PDF + ATS plain text
              </div>
            </div>
          ))}
        </div>

        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            fontSize: 21,
            color: "#9ca3af",
            borderTop: "2px solid #2a2b33",
            paddingTop: 20,
          }}
        >
          <div style={{ display: "flex" }}>Two versions · same verified facts</div>
          <div style={{ display: "flex", color: "#ff8000" }}>asish-engineering-world.vercel.app/recruiter</div>
        </div>
      </div>
    ),
    size
  );
}
