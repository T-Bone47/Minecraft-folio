const productionOrigin = "https://asish-engineering-world.vercel.app";

/**
 * Files this project serves from /public. Generated documents and terminal
 * output must reference these instead of typing a filename, so a rename cannot
 * leave a 404 behind a "download resume" button.
 */
export const siteAssets = {
  resumePdf: "/Asish_Oliver_M_Resume.pdf",
  /** Role-targeted versions sent by the candidate on 9 December 2026. */
  roleResumes: {
    "ai-ml": {
      pdf: "/Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf",
      text: "/resume/ai-ml.txt",
    },
    "software-engineering": {
      pdf: "/Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
      text: "/resume/software-engineering.txt",
    },
  },
} as const;

export const siteUrls = {
  productionOrigin,
  resume: `${productionOrigin}${siteAssets.resumePdf}`,
} as const;

export const siteIdentity = {
  name: "ASISH OLIVER M",
  productName: "ASISH: THE ENGINEERING FRONTIER",
  primaryRole: ["MOTORSPORT SOFTWARE ENGINEER", "AI / ML ENGINEER"],
  supportingStatement:
    "Building software, simulation, telemetry and intelligent systems for engineering problems.",
  social: {
    email: "dreamteamoliver@gmail.com",
    github: "https://github.com/T-Bone47",
    linkedin: "https://www.linkedin.com/in/asish-oliver-56b454324",
    resumeUrl: siteUrls.resume,
  },
};

export const seo = {
  title: "ASISH OLIVER M — Motorsport Software Engineer & AI/ML Engineer",
  description:
    "Portfolio of Asish Oliver M — building motorsport software, simulation, telemetry and AI/ML systems. Real-time F1 telemetry pipelines, numerical vehicle simulation, and applied machine learning.",
  keywords: [
    "Asish Oliver M",
    "Motorsport Software Engineer",
    "AI/ML Engineer",
    "F1 Telemetry",
    "Lap Time Simulation",
    "RaceMind-AI",
    "Vehicle Dynamics",
    "Voxel Engineering World",
    "Three.js Portfolio",
  ],
};
