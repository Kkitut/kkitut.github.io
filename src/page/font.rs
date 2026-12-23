use leptos::prelude::*;

use crate::component::{Footer, Header};

#[component]
pub fn Font() -> impl IntoView {
    view! {
        <>
            <link rel="stylesheet" href="/style/common.css"/>
            <link rel="stylesheet" href="/style/header.css"/>
            <link rel="stylesheet" href="/style/footer.css"/>
            <link rel="stylesheet" href="/res/font/ovelepare/Ovelepare.css"/>
            <link rel="stylesheet" href="/res/font/overlepare-latin/Overlepare-Latin.css"/>
            <link rel="stylesheet" href="/style/page/font.css"/>
            <link
                rel="stylesheet"
                href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&display=swap"
            />

            <div id="app" lang="en">
                <Header/>

                <main class="font-main">
                    <div class="font-wrap">
                        <h1 class="font-title">"Fonts"</h1>
                        <p class="font-sub">"Typefaces I drew"</p>

                        <a class="font-card" href="/font/ovelepare">
                            <span class="font-script" aria-hidden="true">"Ovelepare"</span>
                            <span class="font-latin" aria-hidden="true">"Overlepare-Latin"</span>
                            <div class="font-info">
                                <h2>"Ovelepare"</h2>
                                <p>"Ovelepare + Overlepare-Latin · 9 weights · SIL\u{a0}OFL\u{a0}1.1"</p>
                                <span class="font-path">"/font/ovelepare"</span>
                            </div>
                        </a>
                    </div>
                </main>

                <Footer/>
            </div>
        </>
    }
}
