use serde::{Deserialize, Serialize};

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
