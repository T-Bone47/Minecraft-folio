use serde::{Deserialize, Serialize};

pub mod chrome_era;
pub mod experience;
pub mod facilities;
pub mod full_resume;
pub mod handoff_data;
pub mod hiring;
pub mod profile;
pub mod project_evidence;
pub mod project_exhibits;
pub mod projects;
pub mod recruiter_summary;
pub mod role_resumes;
pub mod silicon_data;
pub mod site;
pub mod sourcecore_data;
pub mod start_here;
pub mod validate;
pub mod world_constants;

pub use chrome_era::{
    CHROME_CSS_VARIABLES, CHROME_ERA, CHROME_SURFACES, ChromeEra, ChromeSurface, SurfacePattern,
};
pub use experience::{EDUCATION, EXPERIENCE, EducationEntry, ExperienceEntry};
pub use facilities::{
    CollisionBox, Doorway, DoorwayAxis, FACILITIES, FacilityLocation, get_facility_by_id,
    get_facility_by_project_slug,
};
pub use full_resume::{FULL_RESUME, ResumeContent};
pub use hiring::{HIRING_FACTS, HiringFact};
pub use profile::{
    PROFILE_DATA, ProfileAvatar, ProfileData, ProfileEducation, ProfileExperience, ProfileLinks,
    ProfileLocation, ProfileMetadata, SystemAvailability, SystemStatusLevel,
};
pub use project_evidence::{
    Outcome, PROJECT_EVIDENCE, ProjectEvidence, SUPPORTING_SOURCES, SupportingSource,
    SupportingSources,
};
pub use project_exhibits::{EXHIBIT_LEVELS, PROJECT_EXHIBITS, ProjectExhibit};
pub use projects::{
    ArchitectureSection, Decision, EvidenceLevel, EvidenceReview, Metric, PROJECTS, PipelineStage,
    Project, ProjectCategory, ProjectDomain, ProjectLinks, ProjectMedia, ProjectMediaItem,
    ProjectMediaKind, ProjectStatus, featured_projects, get_project_by_slug,
};
pub use recruiter_summary::{
    HiringSnapshotItem, RECRUITER_SUMMARY, RecruiterSummaryData, SummaryContact, SummaryExperience,
    SummaryProject,
};
pub use role_resumes::{
    ROLE_RESUME_IDS, ROLE_RESUMES, RoleResume, RoleResumeEducation, RoleResumeExperience,
    RoleResumeId, RoleResumeProject, RoleResumeSkillGroup, get_role_resume, order_role_resumes,
    resolve_role_resume_id,
};
pub use site::{
    PRIMARY_ROLE, PRODUCTION_ORIGIN, PriorityRole, ROLE_PRIORITY, RoleResumeAsset,
    RoleResumeAssets, RoleTier, SEO, SITE_ASSETS, SITE_COUNTS, SITE_IDENTITY_DATA, SITE_URLS,
    SeoData, SiteAssets, SiteCounts, SiteIdentityData, SiteSocial, SiteUrls, count_word,
};
pub use start_here::{START_HERE_PATH, StartHereLink, StartHereStep};
pub use validate::{ContentProblem, validate_content, validate_content_against};
pub use world_constants::{
    CINEMATIC_CAMERA_PATH, CIRCUIT_WAYPOINTS, CinematicCameraPath, PIT_LANE_WAYPOINTS,
    TRACK_RADIUS, WORLD_BOUNDS, WorldBounds,
};

pub const CANONICAL_SYSTEM_COUNT: usize = 9;
pub const CANONICAL_FACILITY_COUNT: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteIdentity {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub systems_count: usize,
    pub facilities_count: usize,
}

pub const SITE_IDENTITY: SiteIdentity = SiteIdentity {
    title: "ASISH: THE ENGINEERING FRONTIER",
    subtitle: "Chrome Era Industrial Command Console & Voxel Proving Ground",
    systems_count: CANONICAL_SYSTEM_COUNT,
    facilities_count: CANONICAL_FACILITY_COUNT,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_counts_match_spec() {
        assert_eq!(SITE_IDENTITY.systems_count, 9);
        assert_eq!(SITE_IDENTITY.facilities_count, 7);
    }
}
