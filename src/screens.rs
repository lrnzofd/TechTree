use std::time::Duration;

use leptos::{ev::SubmitEvent, leptos_dom::helpers::TimeoutHandle, prelude::*};

use crate::wallet::{Wallet, parse_php, parse_quantity, php};

/// One variant per Figma frame. Values entered along the way travel with the screen.
#[derive(Clone, Copy, PartialEq)]
enum Screen {
    SignIn,
    SignUp,
    Loading,
    Menu,
    Dispose,
    Location { items: u32 },
    DropOff { items: u32 },
    Trees,
    Redeem,
    History,
    Confirm(Action),
    EarnPoints { items: u32 },
    TreePlanted,
    Discount { centavos: u32 },
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Dispose { items: u32 },
    Plant { trees: u32 },
    Redeem { centavos: u32 },
}

#[derive(Clone, Copy)]
struct State {
    screen: RwSignal<Screen>,
    wallet: RwSignal<Wallet>,
    notice: RwSignal<Option<&'static str>>,
    notice_timer: RwSignal<Option<TimeoutHandle>>,
    /// Trees, points and centavos last shown on the menu, so changes can count up from there.
    shown: RwSignal<[u32; 3]>,
    /// The Figma prototype pushes back to the menu after a flow, and dissolves everywhere else.
    pushed: RwSignal<bool>,
}

impl State {
    fn go(self, screen: Screen) {
        self.notice.set(None);
        self.pushed.set(false);
        self.screen.set(screen);
    }

    /// Shows a short message that clears itself, so it never sits on top of a button for long.
    fn notify(self, text: &'static str) {
        if let Some(timer) = self.notice_timer.get_untracked() {
            timer.clear();
        }
        self.notice.set(Some(text));
        let clear = move || self.notice.set(None);
        self.notice_timer
            .set(set_timeout_with_handle(clear, Duration::from_secs(3)).ok());
    }

    fn finish(self) {
        self.go(Screen::Menu);
        self.pushed.set(true);
    }
}

fn state() -> State {
    expect_context()
}

/// Counts from one balance to the next. Jumps straight there if motion is reduced.
fn count_up(from: u32, to: u32) -> ReadSignal<u32> {
    const MILLIS: f64 = 800.0;
    fn tick(value: WriteSignal<u32>, from: f64, to: f64, start: f64) {
        request_animation_frame(move || {
            let t = ((js_sys::Date::now() - start) / MILLIS).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            // try_set hands the value back once the screen is gone, which ends the loop.
            let gone = value.try_set((from + (to - from) * eased).round() as u32);
            if t < 1.0 && gone.is_none() {
                tick(value, from, to, start);
            }
        });
    }

    let reduced = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    if from == to || reduced {
        return signal(to).0;
    }
    let (value, set_value) = signal(from);
    tick(set_value, from.into(), to.into(), js_sys::Date::now());
    value
}

fn today() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:02}/{:02}/{}",
        d.get_month() + 1,
        d.get_date(),
        d.get_full_year()
    )
}

#[component]
pub fn App() -> impl IntoView {
    let app = State {
        screen: RwSignal::new(Screen::SignIn),
        wallet: RwSignal::new(Wallet::sample()),
        notice: RwSignal::new(None),
        notice_timer: RwSignal::new(None),
        shown: RwSignal::new([0; 3]),
        pushed: RwSignal::new(false),
    };
    provide_context(app);

    view! {
        <main class="phone">
            {move || match app.screen.get() {
                Screen::SignIn => view! { <SignIn /> }.into_any(),
                Screen::SignUp => view! { <SignUp /> }.into_any(),
                Screen::Loading => view! { <Loading /> }.into_any(),
                Screen::Menu => view! { <Menu /> }.into_any(),
                Screen::Dispose => view! { <Dispose /> }.into_any(),
                Screen::Location { items } => view! { <Location items /> }.into_any(),
                Screen::DropOff { items } => view! { <DropOff items /> }.into_any(),
                Screen::Trees => view! { <Trees /> }.into_any(),
                Screen::Redeem => view! { <Redeem /> }.into_any(),
                Screen::History => view! { <History /> }.into_any(),
                Screen::Confirm(action) => view! { <Confirm action /> }.into_any(),
                Screen::EarnPoints { items } => view! { <EarnPoints items /> }.into_any(),
                Screen::TreePlanted => view! { <TreePlanted /> }.into_any(),
                Screen::Discount { centavos } => view! { <Discount centavos /> }.into_any(),
            }}
            <p class="notice" role="status">{move || app.notice.get()}</p>
        </main>
    }
}

// ---------- Shared pieces ----------

#[component]
fn StatusBar(#[prop(optional)] light: bool) -> impl IntoView {
    let src = if light {
        "assets/status-light.svg"
    } else {
        "assets/status-dark.svg"
    };
    view! { <div class="status" class:bar=light><img src=src alt="" /></div> }
}

#[component]
fn Nav(#[prop(optional)] active: &'static str) -> impl IntoView {
    let app = state();
    let item = move |name: &'static str, icon: &'static str, target: Option<Screen>| {
        let click = move |_| match target {
            Some(screen) => app.go(screen),
            None => app.notify("This screen isn't in the design yet."),
        };
        view! {
            <button on:click=click aria-current=(name == active).then_some("page")>
                <img src=icon alt="" />
                <span>{name}</span>
            </button>
        }
    };
    view! {
        <nav>
            {item("Settings", "assets/settings.svg", None)}
            {item("Home", "assets/home.svg", Some(Screen::Menu))}
            {item("History", "assets/history.svg", Some(Screen::History))}
            {item("Profile", "assets/profile.svg", None)}
        </nav>
    }
}

/// The outlined pill with its label inside, used for quantities and amounts.
#[component]
fn Pill(
    label: &'static str,
    value: RwSignal<String>,
    #[prop(default = "numeric")] inputmode: &'static str,
) -> impl IntoView {
    view! {
        <label class="pill">
            <span>{label}</span>
            <input type="text" inputmode=inputmode autocomplete="off" bind:value=value />
        </label>
    }
}

#[component]
fn FormError(error: RwSignal<Option<String>>) -> impl IntoView {
    view! { <p class="error" role="alert">{move || error.get()}</p> }
}

#[component]
fn Receipt() -> impl IntoView {
    view! {
        <div class="receipt">
            <span>"Date: " {today()}</span>
            <span>"Branch: 7/11 Metro Manila"</span>
            <span>"Reference Number: 12345678"</span>
        </div>
    }
}

// ---------- Account ----------

#[component]
fn SignIn() -> impl IntoView {
    let app = state();
    let enter = move |_| app.go(Screen::Loading);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        app.go(Screen::Loading);
    };
    view! {
        <section class="screen sign-in">
            <StatusBar />
            <img class="logo" src="assets/logo.png" alt="TechTree" />
            <h1>"Sign In!"</h1>
            <p>"Enter your email and password"</p>
            <form on:submit=submit>
                <input class="box" type="email" placeholder="Email" aria-label="Email" autocomplete="off" />
                <input class="box" type="password" placeholder="Password" aria-label="Password" autocomplete="off" />
                <button class="primary">"LOGIN"</button>
            </form>
            <p class="switch">
                "Dont have an account? "
                <button class="link" on:click=move |_| app.go(Screen::SignUp)>"Sign up"</button>
            </p>
            <hr />
            <p>"Sign In With"</p>
            <div class="social">
                <button on:click=enter aria-label="Facebook"><img src="assets/facebook.svg" alt="" /></button>
                <button on:click=enter aria-label="Google"><img src="assets/google.svg" alt="" /></button>
                <button on:click=enter aria-label="X"><img src="assets/x.svg" alt="" /></button>
            </div>
        </section>
    }
}

#[component]
fn SignUp() -> impl IntoView {
    let app = state();
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        app.go(Screen::SignIn);
    };
    view! {
        <section class="screen sign-up">
            <StatusBar />
            <img class="logo" src="assets/logo.png" alt="TechTree" />
            <h1>"Sign Up!"</h1>
            <p>"First create your account"</p>
            <form on:submit=submit>
                <input class="box" type="text" placeholder="Full Name" aria-label="Full name" autocomplete="off" />
                <input class="box" type="email" placeholder="Email" aria-label="Email" autocomplete="off" />
                <input class="box" type="password" placeholder="Password" aria-label="Password" autocomplete="off" />
                <input class="box" type="password" placeholder="Confirm your password" aria-label="Confirm your password" autocomplete="off" />
                <button class="primary">"SIGN UP"</button>
            </form>
            <p class="switch">
                "Already have an account? "
                <button class="link" on:click=move |_| app.go(Screen::SignIn)>"Login"</button>
            </p>
        </section>
    }
}

#[component]
fn Loading() -> impl IntoView {
    let app = state();
    view! {
        <section class="screen green loading">
            <StatusBar light=true />
            <img class="logo" src="assets/logo.png" alt="TechTree" />
            <button class="press" on:click=move |_| app.go(Screen::Menu)>"PRESS ME"</button>
        </section>
    }
}

// ---------- Main menu and history ----------

#[component]
fn Menu() -> impl IntoView {
    let app = state();
    let before = app.shown.get_untracked();
    let now = app
        .wallet
        .with_untracked(|w| [w.trees, w.points, w.centavos]);
    app.shown.set(now);
    let [trees, points, centavos] = [0, 1, 2].map(|i| count_up(before[i], now[i]));
    let reset = move |_| {
        app.wallet.set(Wallet::sample());
        app.go(Screen::Menu);
        app.notify("Demo reset.");
    };
    view! {
        <section class="screen glow-bottom menu" class:push=app.pushed.get_untracked()>
            <StatusBar light=true />
            <button
                class="bell"
                aria-label="Notifications"
                on:click=move |_| app.notify("No notifications in this demo.")
            >
                <img src="assets/notifications.svg" alt="" />
            </button>
            <button class="reset" on:click=reset>"Reset demo"</button>
            <img class="tree" src="assets/tree.png" alt="" />
            <h1>"TREES PLANTED:" <br /> {trees}</h1>
            <dl>
                <div><dt>"Available Points:"</dt><dd>{points}</dd></div>
                <div><dt>"Discount Earned:"</dt><dd>{move || php(centavos.get())} " PHP"</dd></div>
            </dl>
            <button class="primary" on:click=move |_| app.go(Screen::Dispose)>"DISPOSE E-WASTE"</button>
            <button class="primary tall" on:click=move |_| app.go(Screen::Trees)>"PLANT A TREE!"</button>
            <button class="primary short" on:click=move |_| app.go(Screen::Redeem)>"REDEEM DISCOUNT"</button>
            <Nav active="Home" />
        </section>
    }
}

#[component]
fn History() -> impl IntoView {
    let rows = state().wallet.with_untracked(|w| w.history.clone());
    view! {
        <section class="screen glow-bottom history">
            <StatusBar light=true />
            <h1 class="title">"History"</h1>
            <hr />
            <table>
                <thead><tr><th>"Date:"</th><th>"Transaction:"</th></tr></thead>
                <tbody>
                    {rows.into_iter().map(|row| view! {
                        <tr>
                            <td><div class="date">{row.date}<img src="assets/caret.svg" alt="" /></div></td>
                            <td>
                                {row.lines.into_iter().map(|(label, amount)| view! {
                                    <div class="line"><span>{label}</span><strong>{amount}</strong></div>
                                }).collect_view()}
                            </td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
            <Nav active="History" />
        </section>
    }
}

// ---------- Dispose e-waste ----------

#[component]
fn Dispose() -> impl IntoView {
    let app = state();
    let open = RwSignal::new(false);
    let kind = RwSignal::new(None::<&'static str>);
    let quantity = RwSignal::new(String::new());
    let error = RwSignal::new(None);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if kind.get().is_none() {
            open.set(true);
            error.set(Some("Choose a type of battery.".into()));
            return;
        }
        match parse_quantity(&quantity.get()) {
            Ok(items) => app.go(Screen::Location { items }),
            Err(e) => error.set(Some(e)),
        }
    };
    view! {
        <section class="screen glow-bottom dispose">
            <StatusBar light=true />
            <div class="heading">
                <h1 class="title">"Dispose" <br /> "E - Waste"</h1>
                <img src="assets/battery.svg" alt="" />
            </div>
            <form on:submit=submit>
                <div class="types" class:open=open>
                    <button type="button" aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
                        {move || kind.get().unwrap_or("Types of Batteries")} " >"
                    </button>
                    <Show when=move || open.get()>
                        {["Devices", "Households", "Accessories"].map(|name| view! {
                            <button type="button" on:click=move |_| {
                                kind.set(Some(name));
                                error.set(None);
                                open.set(false);
                            }>{name}</button>
                        }).collect_view()}
                    </Show>
                </div>
                <Pill label="Quantity:" value=quantity />
                <FormError error />
                <button class="primary">"CONFIRM"</button>
            </form>
            <Nav />
        </section>
    }
}

#[component]
fn Location(items: u32) -> impl IntoView {
    let app = state();
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        app.go(Screen::DropOff { items });
    };
    view! {
        <section class="screen glow-top location move-in">
            <StatusBar />
            <h1 class="title shadow">"Enter" <br /> "Your" <br /> "Location"</h1>
            <form on:submit=submit>
                <input class="box" type="text" placeholder="Location" aria-label="Location" autocomplete="off" />
                <img class="map" src="assets/map-location.png" alt="Map of Metro Manila" />
                <button class="primary">"CONFIRM"</button>
            </form>
        </section>
    }
}

#[component]
fn DropOff(items: u32) -> impl IntoView {
    let app = state();
    view! {
        <section class="screen glow-top drop-off move-in">
            <StatusBar />
            <h1 class="shadow">"Drop Off Location" <br /> "Near You"</h1>
            <img class="map" src="assets/map-dropoff.png" alt="Map of 7-Eleven drop-off branches in Metro Manila" />
            <button class="primary" on:click=move |_| app.go(Screen::Confirm(Action::Dispose { items }))>"CONFIRM"</button>
            <Nav />
        </section>
    }
}

// ---------- Plant and redeem ----------

#[component]
fn Trees() -> impl IntoView {
    let app = state();
    let quantity = RwSignal::new(String::new());
    let error = RwSignal::new(None);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let checked = parse_quantity(&quantity.get())
            .and_then(|trees| app.wallet.with(|w| w.check_plant(trees)).map(|()| trees));
        match checked {
            Ok(trees) => app.go(Screen::Confirm(Action::Plant { trees })),
            Err(e) => error.set(Some(e)),
        }
    };
    view! {
        <section class="screen glow-bottom trees">
            <StatusBar light=true />
            <h1 class="title">"Plant a Tree"</h1>
            <img class="tree" src="assets/tree.png" alt="" />
            <p class="total">"Accumulated Points:" <br /> {move || app.wallet.with(|w| w.points)}</p>
            <form on:submit=submit>
                <Pill label="Quantity:" value=quantity />
                <FormError error />
                <button class="primary">"CONFIRM"</button>
            </form>
            <Nav />
        </section>
    }
}

#[component]
fn Redeem() -> impl IntoView {
    let app = state();
    let amount = RwSignal::new(String::new());
    let error = RwSignal::new(None);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let checked = parse_php(&amount.get()).and_then(|centavos| {
            app.wallet
                .with(|w| w.check_redeem(centavos))
                .map(|()| centavos)
        });
        match checked {
            Ok(centavos) => app.go(Screen::Confirm(Action::Redeem { centavos })),
            Err(e) => error.set(Some(e)),
        }
    };
    view! {
        <section class="screen glow-bottom redeem">
            <StatusBar light=true />
            <h1 class="title">"Redeem Discount Points"</h1>
            <hr />
            <p class="total">"Total Discount:" <br /> {move || app.wallet.with(|w| php(w.centavos))}</p>
            <form on:submit=submit>
                <Pill label="Enter Here:" value=amount inputmode="decimal" />
                <FormError error />
                <button class="primary">"Generate Bar Code"</button>
            </form>
            <Nav />
        </section>
    }
}

// ---------- Confirmation and results ----------

#[component]
fn Confirm(action: Action) -> impl IntoView {
    let app = state();
    let yes = move |_| match action {
        Action::Dispose { items } => app.go(Screen::EarnPoints { items }),
        Action::Redeem { centavos } => app.go(Screen::Discount { centavos }),
        Action::Plant { trees } => {
            // Already checked on the Trees screen; on failure stay put rather than thank the user.
            if app
                .wallet
                .try_update(|w| w.plant(trees, today()))
                .is_some_and(|r| r.is_ok())
            {
                app.go(Screen::TreePlanted);
            }
        }
    };
    view! {
        <section class="screen green big-tree confirm">
            <StatusBar light=true />
            <h1 class="title shadow">"Do You" <br /> "Want to Continue?"</h1>
            <button class="primary" on:click=yes>"YES"</button>
            <button class="primary" on:click=move |_| app.finish()>"NO"</button>
        </section>
    }
}

/// DONE stands in for the cashier scanning the barcode, so balances change only then.
#[component]
fn Barcode(#[prop(optional)] earn: bool, done: Callback<()>) -> impl IntoView {
    let title = if earn {
        "TO EARN POINTS"
    } else {
        "TO REDEEM YOUR DISCOUNT"
    };
    view! {
        <section class="screen green big-tree low barcode" class:earn=earn>
            <StatusBar light=true />
            <h1 class="title shadow">{title}</h1>
            <p class="shadow">"PRESENT THIS TO THE CASHIER!"</p>
            <div class="ticket"><div class="bars"><img src="assets/barcode.png" alt="Sample barcode 978123456789" /></div>
            <Receipt /></div>
            <button class="primary" on:click=move |_| done.run(())>"DONE"</button>
        </section>
    }
}

#[component]
fn EarnPoints(items: u32) -> impl IntoView {
    let app = state();
    let done = Callback::new(move |()| {
        app.wallet.update(|w| w.dispose(items, today()));
        app.finish();
    });
    view! { <Barcode earn=true done /> }
}

#[component]
fn Discount(centavos: u32) -> impl IntoView {
    let app = state();
    let done = Callback::new(move |()| {
        if app
            .wallet
            .try_update(|w| w.redeem(centavos, today()))
            .is_some_and(|r| r.is_ok())
        {
            app.finish();
        }
    });
    view! { <Barcode done /> }
}

#[component]
fn TreePlanted() -> impl IntoView {
    let app = state();
    view! {
        <section class="screen green big-tree planted">
            <StatusBar light=true />
            <h1 class="title shadow">"THANK YOU" <br /> "FOR PLANTING!"</h1>
            <div class="ticket"><Receipt /></div>
            <button class="primary" on:click=move |_| app.finish()>"RETURN"</button>
        </section>
    }
}
