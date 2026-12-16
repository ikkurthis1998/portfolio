use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Only finished work with a public destination belongs in this catalog.
/// Home, Work, project details and the printable resume share this order.
pub struct Project {
    pub name: &'static str,
    pub slug: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub description: &'static str,
    pub language: &'static str,
    pub url: &'static str,
    pub mobile: Option<MobileApps>,
    pub topics: &'static [&'static str],
    pub art: ProjectArt,
}

pub struct MobileApps {
    pub app_store: &'static str,
    pub testflight: &'static str,
    pub beta_guide: &'static str,
    pub android_group: &'static str,
    pub android_opt_in: &'static str,
}

pub enum ProjectArt {
    AppIcon(&'static str),
    Themed { light: &'static str, dark: &'static str },
}

pub const PROJECTS: &[Project] = &[
    Project {
        name: "Thelivi",
        // Preserve the original public project URL.
        slug: "intelligence",
        category: "AI assistant",
        summary: "An AI assistant for the web, iPhone, iPad and Android (beta). It searches your files and the web, cites sources and remembers context across chats.",
        description: "I built Thelivi for the web, iPhone and iPad. The Android app is in closed beta. You can group chats and files by project, check the sources behind an answer and schedule recurring tasks such as a daily briefing.",
        language: "Go, TypeScript, Swift, Kotlin",
        url: "https://thelivi.isree.dev/",
        mobile: Some(MobileApps {
            app_store: "https://apps.apple.com/app/id6790257232",
            testflight: "https://testflight.apple.com/join/dR5T36XP",
            beta_guide: "https://thelivi.isree.dev/beta",
            android_group: "https://groups.google.com/g/thelivi-testers",
            android_opt_in: "https://play.google.com/apps/testing/dev.isree.intelligence",
        }),
        topics: &["Go", "Next.js", "SwiftUI", "Kotlin", "Temporal", "SurrealDB"],
        art: ProjectArt::AppIcon("/assets/v2/thelivi-icon.svg"),
    },
    Project {
        name: "Airfoil Analysis",
        slug: "airfoil-analysis",
        category: "Aerospace",
        summary: "A Python tool that runs XFOIL simulations on airfoils from the University of Illinois database.",
        description: "I built a Python tool to take airfoil coordinates from the UIUC database and run aerodynamic analyses in XFOIL. The repository includes an example notebook and sample results.",
        language: "Python",
        url: "https://github.com/ikkurthis1998/Airfoil_Analysis",
        mobile: None,
        topics: &["Python", "XFOIL", "Numerical analysis"],
        art: ProjectArt::Themed {
            light: "/assets/v2/project-airfoil-light.webp",
            dark: "/assets/v2/project-airfoil-dark.webp",
        },
    },
    Project {
        name: "Genetic Algorithm Optimization",
        slug: "genetic-algorithm-optimization",
        category: "Algorithms",
        summary: "A Python notebook that shows how a genetic algorithm searches for an optimum using contour plots.",
        description: "I wrote this notebook for a multidisciplinary design optimization course at Amrita. It uses a genetic algorithm to optimize functions of several variables and visualizes the search on a contour plot.",
        language: "Python",
        url: "https://github.com/ikkurthis1998/Genetic-Algorithm-Python",
        mobile: None,
        topics: &["Python", "Genetic algorithms", "Optimization", "Visualization"],
        art: ProjectArt::Themed {
            light: "/assets/v2/project-ga-light.webp",
            dark: "/assets/v2/project-ga-dark.webp",
        },
    },
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Experience {
    pub title: String,
    pub company: String,
    pub duration: String,
    pub description: String,
    pub technologies: Vec<String>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub logo_zoom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Skill {
    pub name: String,
    pub level: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PortfolioData {
    pub about: String,
    pub summary: String,
    pub experiences: Vec<Experience>,
    pub skills: Vec<Skill>,
}

// Curated from https://www.linkedin.com/in/ikkurthis1998/ on 2026-09-14.
// Shared by About, Resume and the local snapshot; no production database writes.
#[cfg(feature = "ssr")]
fn current_experiences() -> Vec<Experience> {
    serde_json::from_str(include_str!("../content/experience.json"))
        .expect("checked-in experience content must be valid")
}

#[server(FetchPortfolioData, "/api")]
pub async fn fetch_portfolio_data() -> Result<PortfolioData, ServerFnError> {
    // An explicit development-only snapshot of already-public content for offline UI review.
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var("PORTFOLIO_PREVIEW_DATA") {
        let json = std::fs::read_to_string(path).map_err(|_| ServerFnError::new("Preview data unavailable"))?;
        let mut data: PortfolioData = serde_json::from_str(&json).map_err(|_| ServerFnError::new("Invalid preview data"))?;
        data.experiences = current_experiences();
        return Ok(data);
    }
    use crate::db::get_db;
    let db = get_db().await?;

    // Experience and projects are curated in source.
    let sql = "SELECT about, summary FROM profile LIMIT 1;\n\
               SELECT * FROM skill;";
    let r = db
        .query(sql)
        .await
        .map_err(|e| ServerFnError::new(e))?;

    // profile
    let prof = r
        .first()
        .and_then(|v| v.as_array())
        .and_then(|a| a.first());
    let about = prof
        .and_then(|o| o.get("about"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let summary = prof
        .and_then(|o| o.get("summary"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| about.clone());

    // Skills retain the database ordering; experience is curated in source.
    let mut skills: Vec<(i64, i64, Skill)> = r
        .get(1)
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|o| {
                    let s: Skill = from_row(o, "skill")?;
                    Some((int_field(o, "display_order"), int_field(o, "seq"), s))
                })
                .collect()
        })
        .unwrap_or_default();
    skills.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let skills: Vec<Skill> = skills.into_iter().map(|(_, _, s)| s).collect();

    Ok(PortfolioData {
        about,
        summary,
        experiences: current_experiences(),
        skills,
    })
}

#[cfg(feature = "ssr")]
fn int_field(o: &serde_json::Value, k: &str) -> i64 {
    o.get(k).and_then(|v| v.as_i64()).unwrap_or(0)
}

// Deserialize one row, logging (rather than silently dropping) a malformed one so a
// type/shape mismatch surfaces in the logs instead of a record vanishing from the page.
#[cfg(feature = "ssr")]
fn from_row<T: serde::de::DeserializeOwned>(o: &serde_json::Value, kind: &str) -> Option<T> {
    match serde_json::from_value::<T>(o.clone()) {
        Ok(v) => Some(v),
        Err(e) => {
            log::warn!("skipping malformed {kind} row: {e}");
            None
        }
    }
}
