use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

const STORIES_JSON: &str = include_str!("../data/proofcast_stories.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProofCastRole {
    Motorsport,
    Backend,
    Aiml,
    Data,
    Software,
}

impl ProofCastRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Motorsport => "motorsport",
            Self::Backend => "backend",
            Self::Aiml => "aiml",
            Self::Data => "data",
            Self::Software => "software",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PresentationMode {
    #[serde(rename = "RECRUITER_60S")]
    Recruiter60s,
    #[serde(rename = "SHOWCASE_3M")]
    Showcase3m,
    DirectorsCut,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofCastBeat {
    pub id: String,
    pub timestamp_start: f64,
    pub duration: f64,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofCastStory {
    pub role: ProofCastRole,
    pub mode: PresentationMode,
    pub total_duration_seconds: f64,
    pub beats: Vec<ProofCastBeat>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofCastRoleInfo {
    pub role: ProofCastRole,
    pub label: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackState {
    pub is_playing: bool,
    pub current_time: f64,
    pub active_beat_index: usize,
    pub playback_speed: f64,
    pub is_inspecting: bool,
    pub inspected_beat: Option<ProofCastBeat>,
    pub mode: PresentationMode,
    pub role: ProofCastRole,
}

static STORIES_CACHE: LazyLock<IndexMap<String, ProofCastStory>> = LazyLock::new(|| {
    serde_json::from_str(STORIES_JSON).expect("valid embedded proofcast_stories.json")
});

pub fn proofcast_stories() -> &'static IndexMap<String, ProofCastStory> {
    &STORIES_CACHE
}

pub fn compile_proofcast_story(role: ProofCastRole, mode: PresentationMode) -> ProofCastStory {
    let base = proofcast_stories()
        .get(role.as_str())
        .or_else(|| proofcast_stories().get("motorsport"))
        .expect("motorsport story present");

    let multiplier = match mode {
        PresentationMode::DirectorsCut => 6.0,
        PresentationMode::Showcase3m => 3.0,
        PresentationMode::Recruiter60s => 1.0,
    };
    let beat_duration = 10.0 * multiplier;
    let mut current_ts = 0.0;
    let beats: Vec<ProofCastBeat> = base
        .beats
        .iter()
        .map(|b| {
            let mut next = b.clone();
            next.timestamp_start = current_ts;
            next.duration = beat_duration;
            current_ts += beat_duration;
            next
        })
        .collect();

    ProofCastStory {
        role: base.role,
        mode,
        total_duration_seconds: current_ts,
        beats,
        extra: base.extra.clone(),
    }
}

pub fn get_available_proofcast_roles() -> Vec<ProofCastRoleInfo> {
    vec![
        ProofCastRoleInfo {
            role: ProofCastRole::Motorsport,
            label: "Motorsport Simulation",
            description: "60 Hz vehicle physics, RaceMind tyre degradation, and 3D spline telemetry.",
        },
        ProofCastRoleInfo {
            role: ProofCastRole::Backend,
            label: "Distributed & Backend",
            description: "Provider fault isolation, canonical event models, and TimescaleDB hypertables.",
        },
        ProofCastRoleInfo {
            role: ProofCastRole::Aiml,
            label: "Machine Learning / AI",
            description: "Kinematic feature extraction, 4th-order polynomial degradation, and MCTS race search.",
        },
        ProofCastRoleInfo {
            role: ProofCastRole::Data,
            label: "Data Systems Architecture",
            description: "High-throughput stream processing, schema validation, and timeseries compression.",
        },
        ProofCastRoleInfo {
            role: ProofCastRole::Software,
            label: "Full-Stack & Systems",
            description: "End-to-end architecture, 116 automated tests, and Impeccable design craftsmanship.",
        },
    ]
}

pub struct ProofCastPlaybackController {
    story: ProofCastStory,
    state: PlaybackState,
}

impl ProofCastPlaybackController {
    pub fn new(story: ProofCastStory) -> Self {
        let mode = story.mode;
        let role = story.role;
        Self {
            story,
            state: PlaybackState {
                is_playing: false,
                current_time: 0.0,
                active_beat_index: 0,
                playback_speed: 1.0,
                is_inspecting: false,
                inspected_beat: None,
                mode,
                role,
            },
        }
    }

    pub fn state(&self) -> &PlaybackState {
        &self.state
    }

    pub fn story(&self) -> &ProofCastStory {
        &self.story
    }

    pub fn active_beat(&self) -> Option<&ProofCastBeat> {
        self.story
            .beats
            .get(self.state.active_beat_index)
            .or_else(|| self.story.beats.first())
    }

    pub fn play(&mut self) {
        self.state.is_playing = true;
        self.state.is_inspecting = false;
    }

    pub fn pause(&mut self) {
        self.state.is_playing = false;
    }

    pub fn toggle_play(&mut self) {
        if self.state.is_playing {
            self.pause();
        } else {
            self.play();
        }
    }

    pub fn seek(&mut self, seconds: f64) {
        if !seconds.is_finite() {
            return;
        }
        self.state.current_time = seconds.clamp(0.0, self.story.total_duration_seconds);
        self.update_active_beat_index();
    }

    pub fn jump_to_chapter(&mut self, chapter_index: usize) {
        if let Some(beat) = self.story.beats.get(chapter_index) {
            let start = beat.timestamp_start;
            self.seek(start);
        }
    }

    pub fn inspect_beat(&mut self, beat: Option<ProofCastBeat>) {
        self.pause();
        self.state.is_inspecting = true;
        self.state.inspected_beat = beat.or_else(|| self.active_beat().cloned());
    }

    pub fn close_inspection(&mut self) {
        self.state.is_inspecting = false;
        self.state.inspected_beat = None;
    }

    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() && speed > 0.0 {
            self.state.playback_speed = speed.clamp(0.25, 4.0);
        }
    }

    pub fn tick(&mut self, dt_seconds: f64) {
        if !self.state.is_playing || !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let next = self.state.current_time + dt_seconds * self.state.playback_speed;
        if next >= self.story.total_duration_seconds {
            self.state.current_time = self.story.total_duration_seconds;
            self.update_active_beat_index();
            self.pause();
        } else {
            self.state.current_time = next;
            self.update_active_beat_index();
        }
    }

    pub fn update_story(&mut self, new_story: ProofCastStory) {
        self.pause();
        self.state.current_time = 0.0;
        self.state.active_beat_index = 0;
        self.state.mode = new_story.mode;
        self.state.role = new_story.role;
        self.state.inspected_beat = None;
        self.state.is_inspecting = false;
        self.story = new_story;
    }

    fn update_active_beat_index(&mut self) {
        let time = self.state.current_time;
        let len = self.story.beats.len();
        let mut index = 0usize;
        for (i, b) in self.story.beats.iter().enumerate() {
            if time >= b.timestamp_start && time < b.timestamp_start + b.duration {
                index = i;
                break;
            }
            if time >= b.timestamp_start + b.duration && i + 1 == len {
                index = i;
            }
        }
        self.state.active_beat_index = index;
    }
}
