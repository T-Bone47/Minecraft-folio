use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Original ASISH identity; historical inspiration is not team affiliation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromeEra {
    pub edition: Cow<'static, str>,
    pub silver: Cow<'static, str>,
    pub bright: Cow<'static, str>,
    pub red: Cow<'static, str>,
    pub deep_red: Cow<'static, str>,
    pub carbon: Cow<'static, str>,
    pub graphite: Cow<'static, str>,
    pub white: Cow<'static, str>,
    pub metal: Cow<'static, str>,
    pub status: Cow<'static, str>,
    pub warning: Cow<'static, str>,
    pub data: Cow<'static, str>,
}

pub const CHROME_ERA: ChromeEra = ChromeEra {
    edition: Cow::Borrowed("CHROME ERA ENGINEERING CAMPUS"),
    silver: Cow::Borrowed("#C8CDD2"),
    bright: Cow::Borrowed("#E8EBED"),
    red: Cow::Borrowed("#D71D35"),
    deep_red: Cow::Borrowed("#A51125"),
    carbon: Cow::Borrowed("#171A20"),
    graphite: Cow::Borrowed("#292D34"),
    white: Cow::Borrowed("#F4F3EF"),
    metal: Cow::Borrowed("#7E8790"),
    status: Cow::Borrowed("#64C99B"),
    warning: Cow::Borrowed("#E9B958"),
    data: Cow::Borrowed("#79AAD4"),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SurfacePattern {
    Metal,
    Paint,
    Carbon,
    Floor,
    Light,
    Glass,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChromeSurface {
    pub base: String,
    pub pattern: SurfacePattern,
    pub metalness: f32,
    pub roughness: f32,
}

pub static CHROME_SURFACES: LazyLock<BTreeMap<String, ChromeSurface>> = LazyLock::new(|| {
    let entries = [
        ("engineer_hair", "#302019", SurfacePattern::Paint, 0.0, 0.9),
        ("engineer_skin", "#D3A17B", SurfacePattern::Paint, 0.0, 0.85),
        (
            "engineer_trousers",
            CHROME_ERA.carbon.as_ref(),
            SurfacePattern::Paint,
            0.0,
            0.9,
        ),
        (
            "engineer_jacket",
            CHROME_ERA.bright.as_ref(),
            SurfacePattern::Paint,
            0.08,
            0.8,
        ),
        (
            "chrome_polished",
            CHROME_ERA.silver.as_ref(),
            SurfacePattern::Metal,
            0.78,
            0.24,
        ),
        (
            "chrome_brushed",
            CHROME_ERA.bright.as_ref(),
            SurfacePattern::Metal,
            0.55,
            0.43,
        ),
        (
            "chrome_graphite",
            CHROME_ERA.graphite.as_ref(),
            SurfacePattern::Metal,
            0.4,
            0.62,
        ),
        (
            "chrome_carbon",
            CHROME_ERA.carbon.as_ref(),
            SurfacePattern::Carbon,
            0.2,
            0.6,
        ),
        (
            "chrome_red",
            CHROME_ERA.red.as_ref(),
            SurfacePattern::Paint,
            0.35,
            0.38,
        ),
        (
            "chrome_floor",
            CHROME_ERA.metal.as_ref(),
            SurfacePattern::Floor,
            0.28,
            0.68,
        ),
        (
            "chrome_light",
            CHROME_ERA.white.as_ref(),
            SurfacePattern::Light,
            0.0,
            0.65,
        ),
        ("chrome_glass", "#61717C", SurfacePattern::Glass, 0.15, 0.2),
    ];
    entries
        .into_iter()
        .map(|(k, base, pattern, metalness, roughness)| {
            (
                k.to_string(),
                ChromeSurface {
                    base: base.to_string(),
                    pattern,
                    metalness,
                    roughness,
                },
            )
        })
        .collect()
});

pub static CHROME_CSS_VARIABLES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    [
        ("--chrome-silver", CHROME_ERA.silver.as_ref()),
        ("--chrome-bright", CHROME_ERA.bright.as_ref()),
        ("--chrome-red", CHROME_ERA.red.as_ref()),
        ("--chrome-deep-red", CHROME_ERA.deep_red.as_ref()),
        ("--chrome-carbon", CHROME_ERA.carbon.as_ref()),
        ("--chrome-graphite", CHROME_ERA.graphite.as_ref()),
        ("--chrome-white", CHROME_ERA.white.as_ref()),
        ("--chrome-metal", CHROME_ERA.metal.as_ref()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
});
