use leptos::prelude::*;

use crate::component::{Footer, Header};

const REPO: &str = "https://github.com/Kkitut/Ovelepare";
const RELEASES: &str = "https://github.com/Kkitut/Ovelepare/releases";
const LICENSE: &str = "https://github.com/Kkitut/Ovelepare/blob/main/LICENSE.md";

const WEIGHTS: [(u16, &str); 9] = [
    (100, "Thin"),
    (200, "ExtraLight"),
    (300, "Light"),
    (400, "Regular"),
    (500, "Medium"),
    (600, "SemiBold"),
    (700, "Bold"),
    (800, "ExtraBold"),
    (900, "Black"),
];

/// A run of glyphs that share one label in the inspector.
type Group = (&'static str, &'static str);

const UPPER: Group = ("Uppercase", "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
const LOWER: Group = ("Lowercase", "abcdefghijklmnopqrstuvwxyz");
const FIGURES: Group = ("Figure", "0123456789");
const SYMBOLS: Group = ("Symbol", ".,!?:;'\"-–—()[]/\\&+=*#@%_<>‘’“”…");
const MORE_SYMBOLS: Group = (
    "Symbol",
    "$€£¥¢^`~{}|¦¡¿«»‹›‚„·•′″°−±×÷≠≈≤≥∞§¶†‡©®™№‰←→↑↓◆◇★☆",
);

struct Family {
    name: &'static str,
    /// CSS class that selects the font, also the prefix for element ids
    id: &'static str,
    /// Repeat the typed text in plain letters under the tester
    reading: bool,
    presets: &'static [(&'static str, &'static str)],
    sets: &'static [(&'static str, &'static [Group])],
}

static SCRIPT: Family = Family {
    name: "Ovelepare",
    id: "ov-script",
    reading: true,
    presets: &[
        ("Phrase", "Open angles, closed circles"),
        ("Pangram", "The quick brown fox jumps over the lazy dog."),
        ("Figures", "Kkitut, 2026 (0123456789)"),
    ],
    sets: &[
        ("Letters", &[UPPER, LOWER]),
        ("Figures and symbols", &[FIGURES, SYMBOLS, MORE_SYMBOLS]),
    ],
};

static LATIN: Family = Family {
    name: "Overlepare-Latin",
    id: "ov-latin",
    reading: false,
    presets: &[
        ("Quote", "In a world flooded with AI, savor art while you can!"),
        ("Pangram", "The quick brown fox jumps over the lazy dog."),
        ("Languages", "Čeština, Français, Español, Łódź, İstanbul, Þór"),
    ],
    sets: &[
        ("Letters", &[UPPER, LOWER]),
        (
            "Accented",
            &[
                (
                    "Accented uppercase",
                    "ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞĀĂĄĆĈĊČĎĐĒĔĖĘĚĜĞĠĢĤĦĨĪĬĮİĲĴĶĹĻĽĿŁŃŅŇŊŌŎŐŒŔŖŘŚŜŞŠŢŤŦŨŪŬŮŰŲŴŶŸŹŻŽȘȚ",
                ),
                (
                    "Accented lowercase",
                    "ßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿāăąćĉċčďđēĕėęěĝğġģĥħĩīĭįıĳĵķĺļľŀłńņňŋōŏőœŕŗřśŝşšţťŧũūŭůűųŵŷźżžșț",
                ),
            ],
        ),
        (
            "Figures and symbols",
            &[FIGURES, SYMBOLS, MORE_SYMBOLS],
        ),
    ],
};

#[component]
fn Tester(family: &'static Family, weight: RwSignal<u16>, text: RwSignal<String>) -> impl IntoView {
    let narrow = window()
        .inner_width()
        .ok()
        .and_then(|width| width.as_f64())
        .is_some_and(|width| width <= 600.0);
    let size = RwSignal::new(if narrow { 44 } else { 72 });
    // hundredths of an em
    let tracking = RwSignal::new(0);
    let id = family.id;

    view! {
        <div class="ov-tester">
            <div class="ov-controls">
                <fieldset class="ov-weights">
                    <legend class="ov-hidden">"Weight"</legend>
                    {WEIGHTS
                        .into_iter()
                        .map(|(value, name)| view! {
                            <label title=name>
                                <input
                                    type="radio"
                                    name=format!("{id}-weight")
                                    aria-label=format!("{value} {name}")
                                    prop:checked=move || weight.get() == value
                                    on:change=move |_| weight.set(value)
                                />
                                <span>{value}</span>
                            </label>
                        })
                        .collect_view()}
                </fieldset>

                <label class="ov-slider">
                    <span>"Size"</span>
                    <input
                        type="range"
                        min="16"
                        max="160"
                        prop:value=move || size.get().to_string()
                        on:input=move |ev| size.set(event_target_value(&ev).parse().unwrap_or(72))
                    />
                    <output>{move || format!("{}px", size.get())}</output>
                </label>

                <label class="ov-slider">
                    <span>"Tracking"</span>
                    <input
                        type="range"
                        min="-5"
                        max="30"
                        prop:value=move || tracking.get().to_string()
                        on:input=move |ev| tracking.set(event_target_value(&ev).parse().unwrap_or(0))
                    />
                    <output>{move || format!("{:.2}em", f64::from(tracking.get()) / 100.0)}</output>
                </label>
            </div>

            // the wrapper mirrors the text so the textarea grows with it
            <div
                class=format!("ov-type {id}")
                data-text=move || text.get()
                style=move || format!(
                    "font-size:{}px;letter-spacing:{:.2}em",
                    size.get(),
                    f64::from(tracking.get()) / 100.0,
                )
            >
                <textarea
                    rows="1"
                    maxlength="300"
                    spellcheck="false"
                    autocomplete="off"
                    autocapitalize="off"
                    aria-label=format!("Sample text in {}", family.name)
                    prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))
                />
            </div>

            <div class="ov-tester-foot">
                {family.reading.then(|| view! { <p class="ov-reading">{move || text.get()}</p> })}
                <div class="ov-presets">
                    {family
                        .presets
                        .iter()
                        .map(|&(label, sample)| view! {
                            <button
                                type="button"
                                aria-pressed=move || (text.get() == sample).to_string()
                                on:click=move |_| text.set(sample.to_owned())
                            >
                                {label}
                            </button>
                        })
                        .collect_view()}
                </div>
            </div>
        </div>
    }
}

#[component]
fn Waterfall(
    family: &'static Family,
    weight: RwSignal<u16>,
    text: RwSignal<String>,
) -> impl IntoView {
    let line = move || {
        let text = text.get();
        if text.trim().is_empty() { family.name.to_owned() } else { text }
    };

    view! {
        <h3 class="ov-label">"Weights"</h3>
        <div class="ov-waterfall">
            {WEIGHTS
                .into_iter()
                .map(|(value, name)| view! {
                    <button
                        type="button"
                        aria-label=format!("{value} {name}")
                        aria-pressed=move || (weight.get() == value).to_string()
                        on:click=move |_| weight.set(value)
                    >
                        <span class="ov-waterfall-name">{value} " " {name}</span>
                        <span
                            class=format!("ov-waterfall-line {}", family.id)
                            style=format!("font-weight:{value}")
                        >
                            {line}
                        </span>
                    </button>
                })
                .collect_view()}
        </div>
    }
}

#[component]
fn Glyphs(family: &'static Family, weight: RwSignal<u16>) -> impl IntoView {
    let first = |set: usize| {
        let (label, glyphs) = family.sets[set].1[0];
        (glyphs.chars().next().unwrap_or('A'), label)
    };
    let set = RwSignal::new(0);
    let picked = RwSignal::new(first(0));
    let hovered = RwSignal::new(None::<(char, &'static str)>);
    let shown = move || hovered.get().unwrap_or_else(|| picked.get());
    let id = family.id;

    view! {
        <div class="ov-glyph-head">
            <h3 class="ov-label">"Glyphs"</h3>
            <fieldset class="ov-sets">
                <legend class="ov-hidden">"Glyph set"</legend>
                {family
                    .sets
                    .iter()
                    .enumerate()
                    .map(|(index, (label, groups))| {
                        let count: usize = groups.iter().map(|(_, g)| g.chars().count()).sum();
                        view! {
                            <label>
                                <input
                                    type="radio"
                                    name=format!("{id}-set")
                                    prop:checked=move || set.get() == index
                                    on:change=move |_| {
                                        set.set(index);
                                        picked.set(first(index));
                                    }
                                />
                                <span>{*label} " " <small>{count}</small></span>
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
        </div>

        <div class="ov-glyphs">
            <div class="ov-inspector">
                <div class="ov-stage" aria-hidden="true">
                    // cap height, x-height and baseline, in font units
                    <i class="ov-cap">"700"</i>
                    <i class="ov-x">"560"</i>
                    <i class="ov-base">"0"</i>
                    <span class=id>{move || shown().0.to_string()}</span>
                </div>
                <div class="ov-readout">
                    <strong>{move || shown().0.to_string()}</strong>
                    <span>{move || shown().1}</span>
                    <span>{move || format!("U+{:04X}", u32::from(shown().0))}</span>
                    <span>{move || weight.get()}</span>
                </div>
            </div>

            <fieldset class="ov-map" on:mouseleave=move |_| hovered.set(None)>
                <legend class="ov-hidden">{format!("{} glyphs", family.name)}</legend>
                {move || {
                    family.sets[set.get()]
                        .1
                        .iter()
                        .map(|&(label, glyphs)| view! {
                            <div class="ov-map-group">
                                {glyphs
                                    .chars()
                                    .map(|glyph| view! {
                                        <label on:mouseenter=move |_| hovered.set(Some((glyph, label)))>
                                            <input
                                                type="radio"
                                                name=format!("{id}-glyph")
                                                aria-label=format!("{label} {glyph}")
                                                prop:checked=move || picked.get().0 == glyph
                                                on:change=move |_| {
                                                    hovered.set(None);
                                                    picked.set((glyph, label));
                                                }
                                            />
                                            <span class=id>{glyph.to_string()}</span>
                                            {family.reading.then(|| view! { <small>{glyph.to_string()}</small> })}
                                        </label>
                                    })
                                    .collect_view()}
                            </div>
                        })
                        .collect_view()
                }}
            </fieldset>
        </div>
    }
}

/// Tester, waterfall and glyph map share one weight.
#[component]
fn Specimen(family: &'static Family) -> impl IntoView {
    let weight = RwSignal::new(400);
    let text = RwSignal::new(family.presets[0].1.to_owned());

    view! {
        <div style=move || format!("--ov-weight:{}", weight.get())>
            <Tester family weight text/>
            <Waterfall family weight text/>
            <Glyphs family weight/>
        </div>
    }
}

/// `O E` on their construction circles, `o e` on their 45° lines.
/// Outlines are the Regular weight, in font units.
#[component]
fn Geometry() -> impl IntoView {
    view! {
        <div class="ov-pair">
            <figure>
                <svg viewBox="-80 0 2140 960" role="img" aria-label="Uppercase O and E drawn on full circles">
                    <g transform="translate(0 870) scale(1 -1)">
                        <path d="M698 467Q698 443 693 421Q689 398 680 377Q671 356 658 337Q646 318 629 301Q613 285 594 272Q575 260 554 251Q532 242 510 238Q487 233 464 233Q441 233 418 238Q396 242 375 251Q354 260 335 272Q315 285 299 301Q283 318 270 337Q257 356 248 377Q240 398 235 421Q231 443 231 467Q231 490 235 512Q240 535 248 556Q257 577 270 596Q283 615 299 632Q315 648 335 661Q354 673 375 682Q396 691 418 695Q441 700 464 700Q487 700 510 695Q532 691 554 682Q575 673 594 661Q613 648 629 632Q646 615 658 596Q671 577 680 556Q689 535 693 512Q698 490 698 467ZM641 467Q641 502 627 534Q614 567 589 591Q564 616 532 630Q499 643 464 643Q429 643 397 630Q364 616 339 591Q314 567 301 534Q288 502 288 467Q288 431 301 399Q314 366 339 342Q364 317 397 303Q429 290 464 290Q499 290 532 303Q564 317 589 342Q614 366 627 399Q641 431 641 467ZM870 420Q876 420 880 416Q884 412 884 406Q883 372 876 338Q868 297 852 259Q836 221 814 187Q791 152 761 123Q732 94 697 71Q663 48 625 32Q587 16 547 8Q506 0 464 0Q423 0 382 8Q342 16 304 32Q265 48 231 71Q197 94 167 123Q138 152 115 187Q92 221 76 259Q61 297 52 338Q46 372 45 406Q44 412 48 416Q52 420 58 420H88Q93 420 97 416Q101 412 101 406Q103 377 108 349Q115 314 129 281Q142 248 162 218Q182 189 207 163Q233 138 263 118Q292 98 325 85Q358 71 393 64Q428 57 464 57Q500 57 535 64Q570 71 603 85Q636 98 666 118Q695 138 721 163Q746 189 766 218Q786 248 800 281Q813 314 820 349Q826 377 827 406Q827 412 831 416Q835 420 841 420Z"/>
                        <path transform="translate(980 0)" d="M766 350Q766 315 760 281Q753 248 740 216Q727 184 708 156Q688 127 664 103Q639 78 611 59Q582 40 550 27Q519 14 485 7Q451 0 416 0Q382 0 348 7Q314 14 282 27Q251 40 222 59Q193 78 169 103Q144 127 125 156Q106 184 93 216Q80 248 73 281Q66 315 66 350Q66 385 73 419Q80 452 93 484Q106 516 125 544Q144 573 169 597Q193 622 222 641Q251 660 282 673Q314 686 348 693Q382 700 416 700Q451 700 485 693Q519 686 550 673Q582 660 611 641Q639 622 664 597Q688 573 708 544Q727 516 740 484Q753 452 760 419Q766 385 766 350ZM710 350Q710 379 704 407Q698 436 687 462Q676 489 660 513Q644 537 624 557Q603 578 579 594Q555 610 529 621Q519 625 510 628Q469 614 434 590Q396 563 367 525Q339 487 324 442Q310 397 310 350Q310 303 324 258Q339 213 367 175Q396 137 434 110Q469 86 510 72Q519 75 529 79Q555 90 579 106Q603 122 624 143Q644 163 660 187Q676 211 687 238Q698 264 704 293Q710 321 710 350ZM401 64Q355 96 322 141Q288 187 270 240Q253 294 253 350Q253 406 270 460Q288 513 322 559Q355 604 401 636Q406 640 411 643Q385 643 359 637Q331 632 304 621Q278 610 254 594Q230 578 209 557Q189 537 173 513Q157 489 146 462Q135 436 129 407Q123 379 123 350Q123 321 129 293Q135 264 146 238Q157 211 173 187Q189 163 209 143Q230 122 254 106Q278 90 304 79Q331 68 359 63Q385 57 411 57Q406 60 401 64Z"/>
                        <g class="ov-guide">
                            <circle cx="464" cy="420" r="420"/>
                            <circle cx="1396" cy="350" r="350"/>
                            <circle cx="1583" cy="350" r="350"/>
                        </g>
                    </g>
                </svg>
                <figcaption><b>"Uppercase"</b>"Mostly round and closed, drawn on full circles"</figcaption>
            </figure>
            <figure>
                <svg viewBox="-380 0 2140 960" role="img" aria-label="Lowercase o and e drawn on 45 degree lines">
                    <g transform="translate(0 870) scale(1 -1)">
                        <path d="M261 504Q265 500 265 494.5Q265 489 261 485L143 368V97L396 350Q400 354 405.5 354Q411 354 415 350L436 329Q440 325 440 319Q440 313 436 309L184 57H455L642 244V546Q642 552 646 556Q650 560 656 560H685Q691 560 695 556Q699 552 699 546V226Q699 221 695 217L482 4Q478 0 472 0H100Q95 0 91 4Q87 8 87 14V386Q87 391 91 395L220 525Q224 529 230 529Q236 529 240 525Z"/>
                        <path transform="translate(860 0)" d="M47 43Q47 49 51 53Q55 57 61 57H311L69 299Q65 303 65 308.5Q65 314 69 318L307 556Q311 560 316 560H365Q372 560 375 553.5Q378 547 373 542L140 308L430 18Q435 13 432 6.5Q429 0 422 0H61Q55 0 51 4Q47 8 47 14Z"/>
                        <g class="ov-guide">
                            <path d="M-404 -100L596 900M-54 -100L946 900M378 -100L1378 900M592 -100L1592 900M1408 -100L408 900"/>
                        </g>
                    </g>
                </svg>
                <figcaption><b>"Lowercase"</b>"Angular and open, cut at 45°"</figcaption>
            </figure>
        </div>
    }
}

#[component]
fn Out(href: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <a href=href target="_blank" rel="noopener noreferrer">{label}</a>
    }
}

#[component]
pub fn Ovelepare() -> impl IntoView {
    view! {
        <>
            <link rel="stylesheet" href="/style/common.css"/>
            <link rel="stylesheet" href="/style/header.css"/>
            <link rel="stylesheet" href="/style/footer.css"/>
            <link rel="stylesheet" href="/style/page/ovelepare.css"/>
            <link
                rel="stylesheet"
                href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&display=swap"
            />

            <div id="app" lang="en">
                <Header/>

                <main class="ov-main">
                    <article class="ov-wrap">
                        <div class="ov-head">
                            <p class="ov-kicker">"Font / Typeface"</p>
                            <h1 class="ov-title">"Ovelepare"</h1>
                            <p class="ov-lead">
                                "A script I made from scratch, plus a Latin companion"
                                <br/>
                                "Nine weights each, free and open source"
                            </p>
                            <div class="ov-links">
                                <Out href=REPO label="Download on GitHub →"/>
                                <Out href=RELEASES label="Releases →"/>
                            </div>
                        </div>

                        // nine letters, nine weights
                        <div class="ov-word" aria-hidden="true">
                            {"Ovelepare"
                                .chars()
                                .zip(WEIGHTS)
                                .map(|(letter, (value, _))| view! {
                                    <span>
                                        <b class="ov-script" style=format!("font-weight:{value}")>
                                            {letter.to_string()}
                                        </b>
                                        <small>{value}</small>
                                    </span>
                                })
                                .collect_view()}
                        </div>

                        <section class="ov-sec">
                            <p class="ov-kicker">"Constructed script"</p>
                            <h2 class="ov-sec-title">"Ovelepare"</h2>
                            <p class="ov-text">
                                "Every letter from A to Z has its own new shape, upper and lower"
                                <br/>
                                "Square dots, plain line quotes"
                            </p>
                            <div class="ov-note">
                                <h3 class="ov-label">"Designer's note"</h3>
                                <p>
                                    "I wanted a futuristic display script of my own,"
                                    " something both round and angular at once"
                                </p>
                                <p>
                                    "It might look like strokes thrown together at random,"
                                    " but letters with similar sounds share subtle traits here and there"
                                </p>
                                <p>
                                    "I tried to leave Latin, Greek, and every other script out of my head,"
                                    " looking only at sound on a blank page"
                                    <br/>
                                    "And that's how Ovelepare came to be"
                                </p>
                            </div>
                            <Geometry/>
                            <Specimen family=&SCRIPT/>
                        </section>

                        <section class="ov-sec">
                            <p class="ov-kicker">"Latin"</p>
                            <h2 class="ov-sec-title">"Overlepare-Latin"</h2>
                            <p class="ov-text">
                                "The readable one—same circles, 45° lines, and square dots,"
                                " plus 191 accented letters and 83 symbols"
                            </p>
                            <div class="ov-pair">
                                <figure>
                                    <p class="ov-pair-word ov-script" aria-hidden="true">"GTV"</p>
                                    <figcaption><b>"Ovelepare"</b>"G, T, and V in the script"</figcaption>
                                </figure>
                                <figure>
                                    <p class="ov-pair-word ov-latin" aria-hidden="true">"GTV"</p>
                                    <figcaption><b>"Overlepare-Latin"</b>"The same three, readable"</figcaption>
                                </figure>
                            </div>
                            <Specimen family=&LATIN/>
                        </section>

                        <section class="ov-sec">
                            <p class="ov-kicker">"OFL-1.1"</p>
                            <h2 class="ov-sec-title">"License and download"</h2>
                            <p class="ov-text">
                                "Free to use anywhere—personal or commercial—under the SIL Open Font License 1.1"
                            </p>
                            <dl class="ov-terms">
                                <div>
                                    <dt>"You may"</dt>
                                    <dd>"Use, embed, modify, and share the fonts"</dd>
                                </div>
                                <div>
                                    <dt>"Conditions"</dt>
                                    <dd>
                                        "Don't sell the font files on their own—keep the license with every copy,"
                                        " and use a different name if you modify and redistribute under OFL 1.1"
                                    </dd>
                                </div>
                                <div>
                                    <dt>"Reserved names"</dt>
                                    <dd>"Ovelepare, Overlepare-Latin"</dd>
                                </div>
                                <div>
                                    <dt>"Copyright"</dt>
                                    <dd>"Copyright (c) 2026 Kkitut"</dd>
                                </div>
                            </dl>
                            <div class="ov-links">
                                <Out href=REPO label="Download on GitHub →"/>
                                <Out href=LICENSE label="Read the license →"/>
                            </div>
                        </section>
                    </article>
                </main>

                <Footer/>
            </div>
        </>
    }
}
