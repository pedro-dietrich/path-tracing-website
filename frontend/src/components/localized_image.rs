use leptos::prelude::*;
use leptos::portal::Portal;

use crate::i18n::Language;
use crate::preferences::Preferences;

fn localized_path(image: &str, language: Language) -> String {
    let suffix = match language {
        Language::En => "-en",
        Language::PtBr => "-ptbr",
    };

    let filename_start = image
        .rfind('/')
        .map_or(0, |index| index + 1);

    match image.rfind('.') {
        Some(index) if index > filename_start => {
            format!("{}{}{}", &image[..index], suffix, &image[index..])
        }
        _ => format!("{}{}", image, suffix),
    }
}

#[component]
pub fn LocalizedImage(
    image: &'static str,
    alt: impl Fn() -> &'static str + Send + Sync + 'static,
    #[prop(default = "")]
    class: &'static str,
    #[prop(default = false)]
    localized: bool,
    #[prop(default = false)]
    expandable: bool,
) -> impl IntoView {
    let prefs = use_context::<Preferences>().expect("Preferences context missing");
    let expanded = RwSignal::new(false);
    let failed_en = RwSignal::new(false);
    let failed_ptbr = RwSignal::new(false);
    let alt = Signal::derive(alt);
    let src = Signal::derive(move || {
        if !localized {
            return image.to_string();
        }

        let language = prefs.language.get();
        let failed = match language {
            Language::En => failed_en.get(),
            Language::PtBr => failed_ptbr.get(),
        };

        if failed {
            image.to_string()
        } else {
            localized_path(image, language)
        }
    });

    let on_image_error = move |_: leptos::ev::ErrorEvent| {
        if !localized || src.get_untracked() == image {
            return;
        }

        match prefs.language.get_untracked() {
            Language::En => failed_en.set(true),
            Language::PtBr => failed_ptbr.set(true),
        }
    };

    let expand_label = Signal::derive(move || {
        match prefs.language.get() {
            Language::En => "Click to enlarge",
            Language::PtBr => "Clique para ampliar",
        }
    });

    let close_label = Signal::derive(move || {
        match prefs.language.get() {
            Language::En => "Close",
            Language::PtBr => "Fechar",
        }
    });

    view! {
        <>
            {
                if expandable {
                    view! {
                        <button
                            type="button"
                            class="localized-image-button"
                            title=move || expand_label.get()
                            on:click=move |_| expanded.set(true)
                        >
                            <img
                                class=format!("localized-image {}", class)
                                src=move || src.get()
                                alt=move || alt.get()
                                on:error=on_image_error
                                loading="lazy"
                            />
                        </button>
                    }.into_any()
                } else {
                    view! {
                        <img
                            class=format!("localized-image {}", class)
                            src=move || src.get()
                            alt=move || alt.get()
                            on:error=on_image_error
                            loading="lazy"
                        />
                    }.into_any()
                }
            }

            <Show when=move || expanded.get()>
                <Portal>
                    <div
                        class="image-lightbox-backdrop"
                        on:click=move |_| expanded.set(false)
                    >
                        <div
                            class="image-lightbox-panel"
                            role="dialog"
                            aria-modal="true"
                            aria-label=move || alt.get()
                            on:click=move |ev: leptos::ev::MouseEvent| {
                                ev.stop_propagation();
                            }
                            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                if ev.key() == "Escape" {expanded.set(false);}
                            }
                        >
                            <button
                                type="button"
                                class="image-lightbox-close"
                                aria-label=move || close_label.get()
                                title=move || close_label.get()
                                on:click=move |_| expanded.set(false)
                            >
                                "×"
                            </button>
                            <img
                                class="image-lightbox-image"
                                src=move || src.get()
                                alt=move || alt.get()
                                on:error=on_image_error
                            />
                        </div>
                    </div>
                </Portal>
            </Show>
        </>
    }
}
