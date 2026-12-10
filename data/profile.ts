export interface SystemAvailability {
  system: string;
  status: "ONLINE" | "READY" | "STANDBY";
  bars: number; // 1 to 10 block bars
}

export interface ProfileExperience {
  title: string;
  company: string;
  period: string;
  description: string;
}

export interface ProfileData {
  name: string;
  roles: string[];
  statement: string;
  location: {
    city: string;
    state: string;
    country: string;
    display: string;
  };
  education: {
    institution: string;
    degree: string;
    specialization: string;
  };
  focusAreas: string[];
  experience: ProfileExperience[];
  links: {
    github: string;
    linkedin: string;
    email: string;
  };
  systemStatus: SystemAvailability[];
  avatar: {
    src: string;
    alt: string;
  };
  metadata: {
    discipline: string;
    world: string;
    year: string;
  };
}

export const profileData: ProfileData = {
  name: "ASISH OLIVER M",
  roles: [
    "AI / ML ENGINEER",
    "SOFTWARE ENGINEER",
    "FULL STACK DEVELOPER",
    "MOTORSPORT SOFTWARE",
  ],
  statement:
    "Building software, simulation, telemetry and intelligent systems for engineering problems.",
  location: {
    city: "Trichy",
    state: "Tamil Nadu",
    country: "India",
    display: "TRICHY · TAMIL NADU · INDIA",
  },
  education: {
    institution: "VIT-AP UNIVERSITY",
    degree: "INTEGRATED M.TECH (EXPECTED 2029)",
    specialization: "COMPUTER SCIENCE & ENGINEERING (CORE)",
  },
  focusAreas: [
    "MOTORSPORT SOFTWARE",
    "TELEMETRY",
    "SIMULATION",
    "AI / ML",
    "RACE ENGINEERING",
    "INTELLIGENT SYSTEMS",
  ],
  experience: [
    {
      title: "AI/ML & Software Development Intern",
      company: "IGNICT",
      period: "Aug 2026 — Present",
      description:
        "Embedding-based semantic retrieval with PostgreSQL/pgvector, deterministic ranking evaluation, and Fastify/Prisma REST APIs.",
    },
  ],
  links: {
    github: "https://github.com/T-Bone47",
    linkedin: "https://www.linkedin.com/in/asish-oliver-56b454324",
    email: "dreamteamoliver@gmail.com",
  },
  systemStatus: [
    { system: "SOFTWARE", status: "READY", bars: 10 },
    { system: "SIMULATION", status: "READY", bars: 10 },
    { system: "TELEMETRY", status: "READY", bars: 10 },
    { system: "AI / ML", status: "READY", bars: 10 },
  ],
  avatar: {
    src: "/world/avatar/asish-race-engineer-portrait.png",
    alt: "ASISH Chrome Era race engineer with silver jacket, red trim and headset",
  },
  metadata: {
    discipline: "AI / ML · SOFTWARE ENGINEERING",
    world: "ENGINEERING WORLD",
    year: "2026",
  },
};

