use std::time::Duration;

use leptos::prelude::*;

use crate::component::{Footer, Header};

const LINES: [&str; 3] = ["미친놈입니다", "끼툿입니다", "저입니다"];
const STAY: Duration = Duration::from_millis(2500);

/// Letters between the left edge of the widest line and this centered one.
/// shortcut: counts every letter as equally wide, measure the lines once they mix in spaces or Latin.
fn indent(line: usize) -> f64 {
    let letters = |text: &str| text.chars().count();
    let widest = LINES.into_iter().map(letters).max().unwrap_or(0);
    (widest - letters(LINES[line])) as f64 / 2.0
}

#[component]
pub fn Me() -> impl IntoView {
    let current = RwSignal::new(0);

    let slide = set_interval(
        move || current.update(|line| *line = (*line + 1) % LINES.len()),
        STAY,
    );
    on_cleanup(move || {
        if let Ok(slide) = slide {
            slide.clear();
        }
    });

    view! {
        <>
            <style>{include_str!("../../style/page/me.css")}</style>

            <div id="app">
                <Header/>

                <main class="me-main">
                    <h1 class="me-title">
                        <span
                            class="me-lead"
                            style=move || format!("--me-indent:{}", indent(current.get()))
                        >
                            "저는"
                        </span>
                        " "
                        <span class="me-lines">
                            {LINES
                                .into_iter()
                                .enumerate()
                                .map(|(line, text)| view! {
                                    <span
                                        class="me-line"
                                        class:me-now=move || current.get() == line
                                        class:me-gone=move || current.get() == (line + 1) % LINES.len()
                                        aria-hidden=move || (current.get() != line).to_string()
                                    >
                                        {text}
                                    </span>
                                })
                                .collect_view()}
                        </span>
                    </h1>
                </main>

                <Footer/>
            </div>
        </>
    }
}
