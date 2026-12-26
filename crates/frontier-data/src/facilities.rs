use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::chrome_era::CHROME_ERA;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoorwayAxis {
    X,
    Z,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Doorway {
    pub axis: DoorwayAxis,
    pub from: f64,
    pub to: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollisionBox {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
    pub doorways: Option<Vec<Doorway>>,
}

impl CollisionBox {
    fn new(min_x: f64, max_x: f64, min_z: f64, max_z: f64) -> Self {
        Self {
            min_x,
            max_x,
            min_z,
            max_z,
            doorways: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FacilityLocation {
    pub id: String,
    pub name: String,
    pub code: String,
    pub tagline: String,
    pub discipline: String,
    pub project_slug: Option<String>,
    pub coordinates: [f64; 3],
    pub approach_position: [f64; 3],
    pub approach_look_at: [f64; 3],
    pub camera_position: [f64; 3],
    pub camera_target: [f64; 3],
    pub color_accent: String,
    pub accent_rgb: [f64; 3],
    pub description: String,
    pub features: Vec<String>,
    pub pad: [f64; 4],
    pub collision: Vec<CollisionBox>,
}

pub static FACILITIES: LazyLock<Vec<FacilityLocation>> = LazyLock::new(|| {
    vec![
        FacilityLocation {
            id: "garage".to_string(),
            name: "Race Engineering Garage".to_string(),
            code: "FAC-01 / GAR".to_string(),
            tagline: "Race Strategy, Sim Telemetry & AI Co-Engineering".to_string(),
            discipline: "Race Engineering & Telemetry Abstraction".to_string(),
            project_slug: Some("racemind-ai".to_string()),
            coordinates: [-12.0, 0.0, -8.0],
            approach_position: [-12.0, 0.0, 3.5],
            approach_look_at: [-12.0, 1.4, -8.0],
            camera_position: [-12.0, 3.2, 0.0],
            camera_target: [-12.0, 1.4, -8.0],
            color_accent: CHROME_ERA.red.to_string(),
            accent_rgb: [0.937, 0.267, 0.267],
            description: "Pit-lane engineering facility housing the telemetry bridge, live strategy board, and original voxel single-seater F1 car.".to_string(),
            features: vec![
                "Voxel Single-Seater F1 Chassis Stand".to_string(),
                "Game-Agnostic UDP Telemetry Terminal".to_string(),
                "Tyre Thermal & Stint Degradation Monitor".to_string(),
                "Live Strategy / Pit Window Interface".to_string(),
            ],
            pad: [-19.0, -5.0, -16.0, 0.0],
            collision: vec![
                CollisionBox::new(-18.5, -5.5, -15.5, -14.0),
                CollisionBox::new(-18.5, -17.0, -14.0, 1.0),
                CollisionBox::new(-7.0, -5.5, -14.0, 1.0),
            ],
        },
        FacilityLocation {
            id: "telemetry".to_string(),
            name: "Telemetry Tower / Race Control".to_string(),
            code: "FAC-02 / CTL".to_string(),
            tagline: "High-Throughput Distributed F1 Telemetry Ingestion".to_string(),
            discipline: "Event Streaming & Real-Time Distributed Systems".to_string(),
            project_slug: Some("live-f1-intelligence".to_string()),
            coordinates: [14.0, 0.0, -18.0],
            approach_position: [14.0, 0.0, -11.5],
            approach_look_at: [14.0, 2.5, -18.0],
            camera_position: [14.0, 5.5, -9.0],
            camera_target: [14.0, 4.0, -18.0],
            color_accent: CHROME_ERA.red.to_string(),
            accent_rgb: [0.231, 0.510, 0.965],
            description: "Multilevel timing gantry and race control center ingesting canonical events across four live telemetry providers.".to_string(),
            features: vec![
                "1,067,193 Canonical Event Processing Tower".to_string(),
                "~2,650 Events/Sec Real-Time Ingestion Gantry".to_string(),
                "Multi-Provider Signal Stream (OpenF1, FastF1, Jolpica, SignalR)".to_string(),
                "Real-Time Battle Detection & Degradation Core".to_string(),
            ],
            pad: [8.0, 20.0, -24.0, -12.0],
            collision: vec![
                CollisionBox::new(10.0, 18.0, -22.0, -21.0),
                CollisionBox::new(10.0, 12.5, -15.0, -14.0),
                CollisionBox::new(15.5, 18.0, -15.0, -14.0),
                CollisionBox::new(10.0, 11.0, -21.0, -15.0),
                CollisionBox::new(17.0, 18.0, -21.0, -15.0),
            ],
        },
        FacilityLocation {
            id: "simulation".to_string(),
            name: "Vehicle Simulation Lab".to_string(),
            code: "FAC-03 / SIM".to_string(),
            tagline: "Numerical Quasi-Static Vehicle Performance Modelling".to_string(),
            discipline: "Applied Mathematics & Vehicle Dynamics".to_string(),
            project_slug: Some("f1-lap-time-simulator".to_string()),
            coordinates: [22.0, 0.0, 8.0],
            approach_position: [22.0, 0.0, 16.5],
            approach_look_at: [22.0, 2.0, 8.0],
            camera_position: [16.0, 4.5, 15.0],
            camera_target: [22.0, 2.2, 8.0],
            color_accent: CHROME_ERA.red.to_string(),
            accent_rgb: [0.063, 0.725, 0.506],
            description: "Vehicle performance research cell dedicated to solving lap times via friction circles, aero sensitivity, and grip envelopes.".to_string(),
            features: vec![
                "Quasi-Static Point-Mass Lap Solver".to_string(),
                "G-G Friction Circle Visualization".to_string(),
                "Corner Apex Velocity & Deceleration Traces".to_string(),
                "Aero Balance & Downforce Decompositions".to_string(),
            ],
            pad: [15.0, 29.0, 2.0, 14.0],
            collision: vec![
                CollisionBox::new(17.0, 27.0, 4.0, 5.0),
                CollisionBox::new(17.0, 20.0, 12.0, 13.0),
                CollisionBox::new(24.0, 27.0, 12.0, 13.0),
                CollisionBox::new(26.0, 27.0, 5.0, 12.0),
                CollisionBox::new(17.0, 18.0, 4.0, 6.5),
                CollisionBox::new(17.0, 18.0, 9.5, 12.0),
            ],
        },
        FacilityLocation {
            id: "operations".to_string(),
            name: "Team Operations HQ".to_string(),
            code: "FAC-04 / OPS".to_string(),
            tagline: "F1 Team Management & Strategic Decision Systems".to_string(),
            discipline: "Simulation Game Architecture & Strategic Modelling".to_string(),
            project_slug: Some("f1-race-manager".to_string()),
            coordinates: [-12.0, 0.0, 14.0],
            approach_position: [-12.0, 0.0, 11.2],
            approach_look_at: [-12.0, 2.0, 14.0],
            camera_position: [-4.0, 4.5, 20.0],
            camera_target: [-12.0, 2.0, 14.0],
            color_accent: CHROME_ERA.red.to_string(),
            accent_rgb: [0.961, 0.620, 0.043],
            description: "Strategic headquarters orchestrating race weekend operations, weather radar, tyre allocation, and team resource trees.".to_string(),
            features: vec![
                "Race Weekend Strategy Wall".to_string(),
                "Live Radar & Weather Volatility Array".to_string(),
                "Safety Car & VSC Reaction Matrix".to_string(),
                "Deterministic Unity Simulation Engine".to_string(),
            ],
            pad: [-19.0, -5.0, 8.0, 20.0],
            collision: vec![
                CollisionBox::new(-17.0, -7.0, 17.0, 18.0),
                CollisionBox::new(-17.0, -13.5, 10.0, 11.0),
                CollisionBox::new(-10.5, -7.0, 10.0, 11.0),
                CollisionBox::new(-17.0, -16.0, 11.0, 17.0),
                CollisionBox::new(-8.0, -7.0, 11.0, 17.0),
            ],
        },
        FacilityLocation {
            id: "aiml".to_string(),
            name: "AI / Data Intelligence Lab".to_string(),
            code: "FAC-05 / ML".to_string(),
            tagline: "Data Pipelines, Feature Engineering & Machine Learning".to_string(),
            discipline: "Machine Learning & Natural Language Pipelines".to_string(),
            project_slug: Some("ea-fc-intelligence".to_string()),
            coordinates: [0.0, 0.0, 24.0],
            approach_position: [0.0, 0.0, 16.5],
            approach_look_at: [0.0, 2.2, 24.0],
            camera_position: [0.0, 5.0, 15.0],
            camera_target: [0.0, 2.5, 24.0],
            color_accent: CHROME_ERA.red.to_string(),
            accent_rgb: [0.545, 0.361, 0.965],
            description: "Twin-cluster AI facility housing the EA FC player intelligence matrices and VyaparPulse offline voice-to-forecast pipelines.".to_string(),
            features: vec![
                "EA FC Player Vector Representation Server".to_string(),
                "VyaparPulse Vosk Offline Audio Ingestion Engine".to_string(),
                "XGBoost Revenue Forecasting Node".to_string(),
                "FastAPI Ledger & Reconciliation Core".to_string(),
            ],
            pad: [-9.0, 9.0, 18.0, 30.0],
            collision: vec![
                CollisionBox::new(-7.0, -2.5, 20.0, 21.0),
                CollisionBox::new(2.5, 7.0, 20.0, 21.0),
                CollisionBox::new(-7.0, 7.0, 27.0, 28.0),
                CollisionBox::new(-7.0, -6.0, 21.0, 27.0),
                CollisionBox::new(6.0, 7.0, 21.0, 27.0),
            ],
        },
        FacilityLocation {
            id: "hq".to_string(),
            name: "Engineering HQ & Command Monolith".to_string(),
            code: "FAC-00 / HQ".to_string(),
            tagline: "Engineering Trajectory, Systems Arsenal & Direct Contact".to_string(),
            discipline: "Core Systems & Professional Trajectory".to_string(),
            project_slug: None,
            coordinates: [-26.0, 0.0, -22.0],
            approach_position: [-17.0, 0.0, -21.0],
            approach_look_at: [-26.0, 2.5, -22.0],
            camera_position: [-18.0, 5.5, -14.0],
            camera_target: [-26.0, 3.0, -22.0],
            color_accent: CHROME_ERA.red.to_string(),
            accent_rgb: [0.024, 0.714, 0.831],
            description: "Central command monolith detailing professional engineering experience, system architecture principles, and communication terminals.".to_string(),
            features: vec![
                "Motorsport Engineering Career Timeline".to_string(),
                "Technical Arsenal & Software Stack Matrix".to_string(),
                "Direct Terminal Uplink (dreamteamoliver@gmail.com)".to_string(),
                "Return to Canonical Engineering Portfolio Portal".to_string(),
            ],
            pad: [-33.0, -19.0, -28.0, -14.0],
            collision: vec![
                CollisionBox::new(-32.0, -20.0, -27.0, -26.0),
                CollisionBox::new(-32.0, -20.0, -16.0, -15.0),
                CollisionBox::new(-32.0, -31.0, -26.0, -16.0),
                CollisionBox::new(-21.0, -20.0, -26.0, -23.5),
                CollisionBox::new(-21.0, -20.0, -18.5, -16.0),
            ],
        },
        FacilityLocation {
            id: "collaboration".to_string(),
            name: "Frontier Handoff — Engineering Collaboration Centre".to_string(),
            code: "FAC-06 / HND".to_string(),
            tagline: "Engineering Ownership, Code Review & Developer Handover".to_string(),
            discipline: "Engineering Ownership, Review & Maintainability".to_string(),
            project_slug: None,
            coordinates: [-26.0, 0.0, -2.0],
            approach_position: [-26.0, 0.0, 5.6],
            approach_look_at: [-26.0, 1.8, -2.0],
            camera_position: [-17.0, 6.0, 6.0],
            camera_target: [-26.0, 2.0, -2.0],
            color_accent: "#f9cf59".to_string(),
            accent_rgb: [0.976, 0.812, 0.349],
            description: "Chrome collaboration facility housing the developer handover terminal, the ownership archive, the decision court, the code review workbench, the walkthrough library and the work order board. Every station opens the same evidence the accessible /handoff routes use.".to_string(),
            features: vec![
                "Project Handover Terminal (RaceMind, Sentinel, EA FC)".to_string(),
                "Ownership Archive — withheld claims and their reasons".to_string(),
                "Engineering Decision Court".to_string(),
                "Code Review Workbench with before/after source".to_string(),
                "Work Order Board with acceptance criteria".to_string(),
                "Technical Discussion Desk — drafts only, never auto-sends".to_string(),
            ],
            pad: [-33.0, -19.0, -10.0, 7.0],
            collision: vec![
                CollisionBox::new(-32.0, -20.0, -8.8, -8.0),
                CollisionBox::new(-32.0, -27.6, 3.8, 4.6),
                CollisionBox::new(-24.4, -20.0, 3.8, 4.6),
                CollisionBox::new(-32.0, -31.2, -8.0, 4.6),
                CollisionBox::new(-20.8, -20.0, -8.0, 4.6),
            ],
        },
    ]
});

pub fn get_facility_by_id(id: &str) -> Option<&'static FacilityLocation> {
    FACILITIES.iter().find(|f| f.id == id)
}

pub fn get_facility_by_project_slug(slug: &str) -> Option<&'static FacilityLocation> {
    FACILITIES
        .iter()
        .find(|f| f.project_slug.as_deref() == Some(slug))
}
