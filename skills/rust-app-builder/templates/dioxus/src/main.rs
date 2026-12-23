use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq, Routable)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/item/:id")]
    Item { id: u32 },
}

fn main() {
    dioxus::launch(|| rsx! { Router::<Route> {} });
}

#[component]
fn Shell() -> Element {
    rsx! {
        nav { Link { to: Route::Home {}, "Home" } }
        Outlet::<Route> {}
    }
}

#[component]
fn Home() -> Element {
    let mut items = use_signal(|| vec![1u32, 2]);
    let total = use_memo(move || items.read().len()); // derived, never a second signal
    rsx! {
        h1 { "Items: {total}" }
        button {
            onclick: move |_| {
                let next = items.read().iter().max().copied().unwrap_or(0) + 1;
                items.write().push(next);
            },
            "Add"
        }
        ul {
            for id in items() {
                li { key: "{id}", Link { to: Route::Item { id }, "Item {id}" } }
            }
        }
    }
}

#[component]
fn Item(id: u32) -> Element {
    rsx! { p { "Item {id}" } }
}
