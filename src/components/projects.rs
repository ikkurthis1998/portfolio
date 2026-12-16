use super::ui::{BackLink, Chips, Contact, TextLink, ThemedImage};
use crate::data::{PROJECTS, Project, ProjectArt};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

#[component]
pub(super) fn AppLinks(project: &'static Project) -> impl IntoView {
    project.mobile.as_ref().map(|apps| view! {
        <div class="app-links">
            <a href=project.url target="_blank" rel="noopener noreferrer">"Web app"</a>
            <a href=apps.app_store target="_blank" rel="noopener noreferrer">"App Store"</a>
            <a href=apps.testflight target="_blank" rel="noopener noreferrer">"TestFlight"</a>
            <a href=apps.beta_guide target="_blank" rel="noopener noreferrer">"Android beta"</a>
        </div>
    })
}

#[component]
pub fn FeaturedProject(project: &'static Project) -> impl IntoView {
    let ProjectArt::AppIcon(icon) = project.art else {
        return view! { <WorkCard project=project/> }.into_any();
    };
    let href = format!("/projects/{}", project.slug);
    view! {
        <article class="card featured-work">
            <div class="section-bar">
                <h2 class="t-display">
                    <a class="app-title" href=href.clone()><img src=icon width="40" height="40" alt=""/>{project.name}</a>
                </h2>
                <span class="badge badge-success">"Live"</span>
            </div>
            <p class="t-prose">{project.summary}</p>
            <Chips items=project.topics.iter().map(|t| t.to_string()).collect()/>
            <div class="work-links">
                <TextLink href=href label="Overview"/>
                <AppLinks project=project/>
            </div>
        </article>
    }.into_any()
}

// An illustration of the research flow from the Thelivi product page.
#[component]
fn ResearchPreview(icon: &'static str) -> impl IntoView {
    view! {
        <span class="research-preview" aria-hidden="true">
            <span class="research-brand"><img src=icon alt=""/>"thelivi"</span>
            <span class="research-question">"Can you verify these numbers?"</span>
            <span class="research-steps">
                {["Planned 6 questions", "Read 23 sources", "Cross-checked the numbers"].into_iter().map(|step| view! {
                    <span>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M20 6 9 17l-5-5"/>
                        </svg>
                        {step}
                    </span>
                }).collect_view()}
                <span>
                    <svg viewBox="0 0 24 24" fill="currentColor">
                        <path d="M12 1 15 9 23 12 15 15 12 23 9 15 1 12 9 9Z"/>
                    </svg>
                    "Writing your answer"
                </span>
            </span>
        </span>
    }
}

#[component]
fn WorkCard(project: &'static Project, #[prop(optional)] image_left: bool) -> impl IntoView {
    let href = format!("/projects/{}", project.slug);
    let art = match project.art {
        ProjectArt::AppIcon(icon) => view! { <ResearchPreview icon=icon/> }.into_any(),
        ProjectArt::Themed { light, dark } => view! {
            <ThemedImage light=light dark=dark alt=format!("{} — project preview", project.name)/>
        }.into_any(),
    };
    view! {
        <article class="work-card" class:image-left=image_left>
            <div class="work-copy">
                <div class="work-head">
                    <p class="eyebrow">{project.category}</p>
                    <h2 class="t-display"><a href=href.clone()>{project.name}</a></h2>
                </div>
                <p class="t-prose">{project.summary}</p>
                <TextLink href=href.clone() label="Explore project"/>
                <AppLinks project=project/>
            </div>
            <a class="work-image" href=href aria-label=format!("Explore {}", project.name) tabindex="-1">{art}</a>
        </article>
    }
}

#[component]
pub fn ProjectsPage() -> impl IntoView {
    view! {
        <Title text="Selected work — Sreemannarayana Ikkurthi"/>
        <div class="wrap page projects-page">
            <header class="heading-main">
                <p class="eyebrow">"Projects"</p>
                <h1 class="t-display-web">"Selected work."</h1>
            </header>
            <div class="work-list">
                {PROJECTS.iter().enumerate().map(|(i, p)| view! { <WorkCard project=p image_left=i % 2 == 1/> }).collect_view()}
            </div>
            <Contact/>
        </div>
    }
}

#[component]
pub fn ProjectDetailPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug").unwrap_or_default();
        match PROJECTS.iter().find(|p| p.slug == slug) {
            Some(p) => view! { <ProjectDetail project=p/> }.into_any(),
            None => view! { <ProjectNotFound/> }.into_any(),
        }
    }
}

#[component]
fn ProjectDetail(project: &'static Project) -> impl IntoView {
    let p = project;
    let link_label = if p.url.starts_with("https://github.com/") { "View source" } else { "Open web app" };
    let title = format!("{} — Sreemannarayana Ikkurthi", p.name);
    view! {
        <Title text=title/>
        <div class="wrap page">
            <header class="detail-heading">
                <BackLink href="/projects" label=format!("Work / {}", p.category)/>
                <h1 class="t-display-web">{p.name}</h1>
                <div class="detail-actions">
                    <a class="btn btn-primary" href=p.url target="_blank" rel="noopener noreferrer">{link_label}</a>
                    {p.mobile.as_ref().map(|apps| view! { <TextLink href=apps.app_store.into() label="App Store" external=true/> })}
                    <span class="t-caption c-2">{p.language}</span>
                </div>
            </header>
            {if let ProjectArt::Themed { light, dark } = p.art {
                Some(view! { <div class="detail-image"><ThemedImage light=light dark=dark alt=format!("{} — project preview", p.name) lazy=false/></div> })
            } else { None }}
            <section class="split" aria-labelledby="overview-title">
                <div class="lead"><p class="eyebrow">"Overview"</p><h2 id="overview-title" class="t-display">"What it does."</h2></div>
                <div class="prose">
                    <p class="t-prose">{p.description}</p>
                    {(!p.topics.is_empty()).then(|| view! { <h3 class="t-headline">"Tools & topics"</h3><Chips items=p.topics.iter().map(|t| t.to_string()).collect()/> })}
                </div>
            </section>
            {p.mobile.as_ref().map(|apps| view! {
                <section class="split" aria-labelledby="beta-title">
                    <div class="lead">
                        <h2 id="beta-title" class="t-display">"Join the beta."</h2>
                        <TextLink href=apps.beta_guide.into() label="Beta guide" external=true/>
                    </div>
                    <div class="prose beta-steps">
                        <h3 class="t-headline">"Android"</h3>
                        <p class="t-prose">
                            "Use the Google account on your phone to "
                            <a href=apps.android_group target="_blank" rel="noopener noreferrer">"join the testers group"</a>
                            ". Then "
                            <a href=apps.android_opt_in target="_blank" rel="noopener noreferrer">"become a tester on Google Play"</a>
                            " and follow the install link."
                        </p>
                        <h3 class="t-headline">"iPhone and iPad"</h3>
                        <p class="t-prose"><a href=apps.testflight target="_blank" rel="noopener noreferrer">"Join the beta on TestFlight"</a></p>
                    </div>
                </section>
            })}
            <div><BackLink href="/projects" label="All projects".into()/></div>
            <Contact/>
        </div>
    }
}

#[component]
fn ProjectNotFound() -> impl IntoView {
    view! {
        <Title text="Project not found — isree.dev"/>
        <div class="wrap page">
            <header class="page-heading">
                <div class="heading-main"><p class="eyebrow">"Projects"</p><h1 class="t-display-web">"Project not found."</h1></div>
                <div class="actions"><TextLink href="/projects".into() label="Explore all work"/></div>
            </header>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_has_stable_routes_and_public_destinations() {
        assert_eq!(
            PROJECTS.iter().map(|p| p.slug).collect::<Vec<_>>(),
            ["intelligence", "airfoil-analysis", "genetic-algorithm-optimization"]
        );
        assert_eq!(PROJECTS[0].url, "https://thelivi.isree.dev/");
        let apps = PROJECTS[0].mobile.as_ref().unwrap();
        assert_eq!(apps.app_store, "https://apps.apple.com/app/id6790257232");
        assert_eq!(apps.testflight, "https://testflight.apple.com/join/dR5T36XP");
        assert_eq!(apps.beta_guide, "https://thelivi.isree.dev/beta");
        assert_eq!(apps.android_group, "https://groups.google.com/g/thelivi-testers");
        assert_eq!(apps.android_opt_in, "https://play.google.com/apps/testing/dev.isree.intelligence");
        for p in &PROJECTS[1..] {
            assert!(p.mobile.is_none());
            assert!(p.url.starts_with("https://github.com/ikkurthis1998/"));
        }
    }

    #[test]
    fn every_project_has_its_artwork() {
        for p in PROJECTS {
            let paths = match p.art {
                ProjectArt::AppIcon(src) => vec![src],
                ProjectArt::Themed { light, dark } => vec![light, dark],
            };
            for path in paths {
                assert!(std::path::Path::new("public").join(&path[1..]).is_file(), "{path}");
            }
        }
    }
}
