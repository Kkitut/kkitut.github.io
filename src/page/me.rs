use leptos::prelude::*;

use crate::component::{Footer, Header};

#[component]
pub fn Me() -> impl IntoView {
    view! {
        <>
            <link rel="stylesheet" href="/style/common.css"/>
            <link rel="stylesheet" href="/style/header.css"/>
            <link rel="stylesheet" href="/style/footer.css"/>
            <link rel="stylesheet" href="/style/page/me.css"/>

            <div id="app" class="me-page">
                <Header/>

                <main class="me-main">
                    <h1 class="me-title">
                        <span class="me-lead">"저는"</span>
                        {" "}
                        <span class="me-word">"미친놈입니다"</span>
                    </h1>
                </main>

                <Footer/>
            </div>
        </>
    }
}
