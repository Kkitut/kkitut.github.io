use leptos::prelude::*;

use crate::component::{Footer, Header};

#[component]
pub fn Err(code: u16) -> impl IntoView {
    view! {
        <>
            <style>{include_str!("../../style/page/err.css")}</style>

            <div id="app">
                <Header/>

                <main class="err-main">
                    <div class="err-content">
                        <span>"!"</span>
                        <small>{code}</small>
                    </div>
                </main>

                <Footer/>
            </div>
        </>
    }
}