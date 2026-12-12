use std::cell::{Cell, RefCell};
use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, CenterBox, CssProvider, Entry,
    EventControllerKey, Label, ListBox, ListBoxRow, Orientation, PolicyType, ScrolledWindow,
    SelectionMode,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::desktop::{load_desktop_apps, DesktopApp};
use crate::exec::{execute_item, run_inline_script, Execution};
use crate::icons::{app_icon, glyph_for, glyph_image, GLYPH_ACCENT, GLYPH_MUTED};
use crate::scripts::load_scripts;
use crate::search::{rank_items, submenu_entries, top_level_entries, EntryKind, SearchItem};
use crate::usage::{state_file, usage_key, UsageStore};

use crate::visibility::Visibility;

const MAX_VISIBLE_RESULTS: usize = 8;

/// Shared handle to the window's mode-exit helper, filled once the window exists.
type ExitSlot = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

/// A dotfiles script that answers inline: typing runs it and lists stdout rows.
#[derive(Clone)]
struct InlineScript {
    title: String,
    path: String,
}

/// Builds one copyable row per inline script output line.
fn copy_items(script_title: &str, lines: Vec<String>) -> Vec<SearchItem> {
    lines
        .into_iter()
        .map(|line| SearchItem {
            title: line.clone(),
            subtitle: script_title.to_string(),
            keywords: Vec::new(),
            kind: EntryKind::Copy { text: line },
        })
        .collect()
}

/// Builds the full index of submenus, desktop apps, and annotated dotfiles scripts.
fn build_catalog() -> Vec<SearchItem> {
    let mut items = Vec::new();

    for (cat, desc) in [
        ("Apps", "Installed applications"),
        ("Scripts", "Scripts from ~/.dotfiles"),
        ("Install", "Install programs and packages"),
        ("Webapps", "Install and manage webapps"),
        ("System", "Maintenance, backup and cleanup"),
    ] {
        items.push(SearchItem {
            title: cat.to_string(),
            subtitle: desc.to_string(),
            keywords: vec![cat.to_lowercase(), "menu".to_string()],
            kind: EntryKind::Submenu {
                category: cat.to_string(),
            },
        });
    }

    for script in load_scripts() {
        items.push(SearchItem {
            title: script.title,
            subtitle: if script.description.is_empty() {
                script.path.clone()
            } else {
                script.description
            },
            keywords: script.keywords,
            kind: EntryKind::Script {
                path: script.path,
                category: script.category,
                terminal: script.terminal,
                output: script.output,
            },
        });
    }

    items.extend(load_desktop_apps().into_iter().map(SearchItem::from));
    items
}

impl From<DesktopApp> for SearchItem {
    fn from(mut app: DesktopApp) -> Self {
        let subtitle = if app.comment.is_empty() {
            app.generic_name.clone().unwrap_or_default()
        } else {
            app.comment
        };
        app.keywords.extend(app.generic_name);
        Self {
            title: app.name,
            subtitle,
            keywords: app.keywords,
            kind: EntryKind::App {
                exec: app.exec,
                terminal: app.terminal,
                icon: app.icon,
            },
        }
    }
}

/// What a command-line invocation asks the resident window to do.
struct CommandRequest {
    background: bool,
    initial_query: Option<String>,
}

/// Inspects forwarded command-line arguments in one place so `--background`
/// keeps its fast path and `--emoji` opens the picker instead of toggling.
fn inspect_command_line(arguments: &[OsString], environ: &[OsString]) -> CommandRequest {
    let flags: Vec<String> = arguments
        .iter()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let background = flags.iter().any(|flag| flag == "--background");
    let emoji = flags.iter().any(|flag| flag == "--emoji");
    let query = environ
        .iter()
        .filter_map(|entry| {
            entry
                .to_string_lossy()
                .strip_prefix("NOIR_LAUNCHER_QUERY=")
                .map(str::to_owned)
        })
        .next()
        .or_else(|| env::var("NOIR_LAUNCHER_QUERY").ok());
    CommandRequest {
        background,
        initial_query: emoji.then(|| query.unwrap_or_else(|| ":".to_string())),
    }
}

/// Runs the primary GTK application and forwards subsequent invocations to it.
pub fn run(start_time: Instant, initial_args: &[&str]) -> glib::ExitCode {
    let bench = env::var("NOIR_LAUNCHER_BENCH").as_deref() == Ok("1");
    let log = env::var("NOIR_LAUNCHER_LOG").as_deref() == Ok("1");
    let flags = if bench {
        gio::ApplicationFlags::HANDLES_COMMAND_LINE | gio::ApplicationFlags::NON_UNIQUE
    } else {
        gio::ApplicationFlags::HANDLES_COMMAND_LINE
    };
    let app = Application::builder()
        .application_id("dev.nandomoreira.noir-launcher")
        .flags(flags)
        .build();

    let entry_slot: Rc<RefCell<Option<Entry>>> = Rc::new(RefCell::new(None));
    let pending_query: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let exit_modes_slot: ExitSlot = Rc::new(RefCell::new(None));

    // Only the primary instance emits `startup`; it stays alive while the window is hidden.
    app.connect_startup(|app| std::mem::forget(app.hold()));
    // A `--background` run builds the window hidden when none exists and otherwise does
    // nothing, so it never toggles a running instance. Any other run toggles the window,
    // except `--emoji`, which always shows the window with the picker query started.
    app.connect_command_line({
        let entry_slot = Rc::clone(&entry_slot);
        let pending_query = Rc::clone(&pending_query);
        let exit_modes_slot = Rc::clone(&exit_modes_slot);
        move |app, command_line| {
            let request = inspect_command_line(&command_line.arguments(), &command_line.environ());
            if !request.background {
                if request.initial_query.is_some() {
                    *pending_query.borrow_mut() = request.initial_query;
                }
                app.activate();
            } else if app.windows().is_empty() {
                load_css();
                build_window(app, log, &entry_slot, &exit_modes_slot);
            }
            0
        }
    });
    app.connect_activate(move |app| {
        let window = app.windows().into_iter().next().unwrap_or_else(|| {
            load_css();
            build_window(app, log, &entry_slot, &exit_modes_slot).upcast()
        });
        if let Some(query) = pending_query.borrow_mut().take() {
            window.present();
            let exit = exit_modes_slot.borrow().clone();
            if let Some(exit) = exit {
                exit();
            }
            if let Some(entry) = entry_slot.borrow().as_ref() {
                entry.set_text(&query);
                entry.grab_focus();
                entry.set_position(-1);
            }
        } else {
            let visibility = if window.is_visible() {
                Visibility::Shown
            } else {
                Visibility::Hidden
            };
            match visibility.toggled() {
                Visibility::Shown => window.present(),
                Visibility::Hidden => window.hide(),
            }
        }

        if bench {
            eprintln!(
                "noir-launcher ready in {}ms",
                start_time.elapsed().as_millis()
            );
            let app = app.clone();
            glib::idle_add_local_once(move || app.quit());
        }
    });

    app.run_with_args(initial_args)
}

fn build_window(
    app: &Application,
    log: bool,
    entry_slot: &Rc<RefCell<Option<Entry>>>,
    exit_modes_slot: &ExitSlot,
) -> ApplicationWindow {
    let catalog = Rc::new(RefCell::new(build_catalog()));
    let state_home = env::var_os("XDG_STATE_HOME");
    let home = env::var_os("HOME");
    let usage_path = state_file(
        state_home.as_deref().map(Path::new),
        home.as_deref().map(Path::new),
    );
    let usage = Rc::new(RefCell::new(
        usage_path
            .as_deref()
            .and_then(|path| UsageStore::load(path).ok())
            .unwrap_or_default(),
    ));
    let active_submenu: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let current_results: Rc<RefCell<Vec<SearchItem>>> = Rc::new(RefCell::new(Vec::new()));
    let inline_script: Rc<RefCell<Option<InlineScript>>> = Rc::new(RefCell::new(None));
    let inline_generation: Rc<Cell<u64>> = Rc::new(Cell::new(0));

    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(640)
        .resizable(false)
        .decorated(false)
        .build();

    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    // Exclusive keyboard focus blocks focus-loss notifications on Umbriel.
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_namespace(Some("noir-launcher"));
    window.set_anchor(Edge::Top, true);
    window.set_margin(Edge::Top, 280);

    let container = GtkBox::new(Orientation::Vertical, 0);
    container.add_css_class("launcher-box");

    let input_row = GtkBox::new(Orientation::Horizontal, 4);
    let submenu_badge = Label::new(None);
    submenu_badge.add_css_class("submenu-badge");
    submenu_badge.set_visible(false);

    let entry = Entry::builder()
        .placeholder_text("Search apps, scripts or type a calculation")
        .hexpand(true)
        .build();
    entry.add_css_class("search-input");
    *entry_slot.borrow_mut() = Some(entry.clone());

    input_row.append(&submenu_badge);
    input_row.append(&entry);
    container.append(&input_row);

    let list_box = ListBox::new();
    list_box.set_selection_mode(SelectionMode::Single);
    list_box.add_css_class("results-list");

    let scrolled = ScrolledWindow::builder()
        .hscrollbar_policy(PolicyType::Never)
        .vscrollbar_policy(PolicyType::Automatic)
        .max_content_height(360)
        .propagate_natural_height(true)
        .child(&list_box)
        .build();
    scrolled.add_css_class("results-scroll");
    scrolled.set_visible(false);
    container.append(&scrolled);

    window.set_child(Some(&container));

    // Clears submenu and inline script mode together so Escape, empty
    // Backspace and hide share one exit path and cancel pending inline runs.
    let exit_modes = {
        let active_submenu = Rc::clone(&active_submenu);
        let inline_script = Rc::clone(&inline_script);
        let inline_generation = Rc::clone(&inline_generation);
        let submenu_badge = submenu_badge.clone();
        Rc::new(move || {
            *active_submenu.borrow_mut() = None;
            *inline_script.borrow_mut() = None;
            inline_generation.set(inline_generation.get().wrapping_add(1));
            submenu_badge.set_visible(false);
        })
    };

    *exit_modes_slot.borrow_mut() = Some(exit_modes.clone());

    let refresh_list = {
        let catalog = Rc::clone(&catalog);
        let usage = Rc::clone(&usage);
        let active_submenu = Rc::clone(&active_submenu);
        let current_results = Rc::clone(&current_results);
        let list_box = list_box.clone();
        let scrolled = scrolled.clone();
        let submenu_badge = submenu_badge.clone();
        let inline_script = Rc::clone(&inline_script);
        let inline_generation = Rc::clone(&inline_generation);

        Rc::new(move |query: &str, force_show: bool| {
            if let Some(inline) = inline_script.borrow().clone() {
                submenu_badge.set_text(&inline.title);
                submenu_badge.set_visible(true);
                let generation = inline_generation.get().wrapping_add(1);
                inline_generation.set(generation);
                if query.trim().is_empty() {
                    populate_list(&list_box, &[]);
                    current_results.borrow_mut().clear();
                    scrolled.set_visible(false);
                    return;
                }
                let path = inline.path.clone();
                let title = inline.title.clone();
                let query = query.to_string();
                let generation_guard = Rc::clone(&inline_generation);
                let inline_script = Rc::clone(&inline_script);
                let list_box = list_box.clone();
                let scrolled = scrolled.clone();
                let current_results = Rc::clone(&current_results);
                glib::timeout_add_local_once(Duration::from_millis(300), move || {
                    if generation_guard.get() != generation {
                        return;
                    }
                    let (tx, rx) = mpsc::channel();
                    std::thread::spawn(move || {
                        let _ = tx.send(run_inline_script(Path::new(&path), &query));
                    });
                    // Poll only while this run is in flight; stale runs stop on their own.
                    glib::timeout_add_local(Duration::from_millis(50), move || {
                        if generation_guard.get() != generation || inline_script.borrow().is_none()
                        {
                            return glib::ControlFlow::Break;
                        }
                        match rx.try_recv() {
                            Ok(Ok(lines)) => {
                                let items = copy_items(&title, lines);
                                populate_list(&list_box, &items);
                                *current_results.borrow_mut() = items;
                                scrolled.set_visible(!current_results.borrow().is_empty());
                                glib::ControlFlow::Break
                            }
                            Ok(Err(error)) => {
                                eprintln!("{error}");
                                populate_list(&list_box, &[]);
                                current_results.borrow_mut().clear();
                                scrolled.set_visible(false);
                                glib::ControlFlow::Break
                            }
                            Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                            Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
                        }
                    });
                });
                return;
            }
            let submenu = active_submenu.borrow().clone();
            if let Some(ref cat) = submenu {
                submenu_badge.set_text(cat);
                submenu_badge.set_visible(true);
            } else {
                submenu_badge.set_visible(false);
            }

            if query.trim().is_empty() && submenu.is_none() && !force_show {
                scrolled.set_visible(false);
                populate_list(&list_box, &[]);
                current_results.borrow_mut().clear();
                return;
            }

            let catalog = catalog.borrow();
            let usage = usage.borrow();
            let ranked = match submenu {
                Some(ref cat) => submenu_entries(query, cat, &catalog, MAX_VISIBLE_RESULTS, &usage),
                None if query.trim().is_empty() => top_level_entries(&catalog),
                None => rank_items(query, &catalog, MAX_VISIBLE_RESULTS, &usage),
            };
            populate_list(&list_box, &ranked);
            *current_results.borrow_mut() = ranked;
            scrolled.set_visible(!current_results.borrow().is_empty());
        })
    };

    {
        let refresh_list = Rc::clone(&refresh_list);
        entry.connect_changed(move |e| {
            refresh_list(&e.text(), false);
        });
    }

    // Development aid for screenshot checks: start with a query already typed.
    if let Ok(query) = env::var("NOIR_LAUNCHER_QUERY") {
        entry.set_text(&query);
    }

    let activate_selected = {
        let current_results = Rc::clone(&current_results);
        let active_submenu = Rc::clone(&active_submenu);
        let inline_script = Rc::clone(&inline_script);
        let inline_generation = Rc::clone(&inline_generation);
        let list_box = list_box.clone();
        let entry = entry.clone();
        let window = window.downgrade();
        let refresh_list = Rc::clone(&refresh_list);

        Rc::new(move || {
            let idx = list_box
                .selected_row()
                .map(|r| r.index() as usize)
                .unwrap_or(0);
            let item = current_results.borrow().get(idx).cloned();
            let Some(item) = item else {
                return;
            };

            if let EntryKind::Submenu { category } = &item.kind {
                *active_submenu.borrow_mut() = Some(category.clone());
                entry.set_text("");
                refresh_list("", true);
                entry.grab_focus();
                return;
            }

            if let EntryKind::Script { path, output, .. } = &item.kind {
                if *output {
                    *active_submenu.borrow_mut() = None;
                    *inline_script.borrow_mut() = Some(InlineScript {
                        title: item.title.clone(),
                        path: path.clone(),
                    });
                    inline_generation.set(inline_generation.get().wrapping_add(1));
                    entry.set_text("");
                    refresh_list("", false);
                    entry.grab_focus();
                    return;
                }
            }

            if let Some(window) = window.upgrade() {
                let execution = execute_item(&item);
                if execution != Execution::KeepOpen {
                    window.hide();
                }
                if execution == Execution::Launched {
                    if let (Some(path), Some(key)) = (&usage_path, usage_key(&item)) {
                        if let Err(error) = usage.borrow_mut().persist_launch(path, &key) {
                            eprintln!("noir-launcher: could not save usage: {error}");
                        }
                    }
                }
            }
        })
    };

    {
        let activate_selected = Rc::downgrade(&activate_selected);
        list_box.connect_row_activated(move |_, _| {
            if let Some(activate_selected) = activate_selected.upgrade() {
                activate_selected();
            }
        });
    }

    let key_controller = EventControllerKey::new();
    key_controller.set_propagation_phase(gtk4::PropagationPhase::Capture);
    {
        let window = window.downgrade();
        let list_box = list_box.clone();
        let entry = entry.clone();
        let active_submenu = Rc::clone(&active_submenu);
        let inline_script = Rc::clone(&inline_script);
        let exit_modes = Rc::clone(&exit_modes);
        let scrolled = scrolled.clone();
        let refresh_list = Rc::clone(&refresh_list);
        let activate_selected = Rc::clone(&activate_selected);

        key_controller.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            match key {
                gdk::Key::Escape => {
                    if active_submenu.borrow().is_some() || inline_script.borrow().is_some() {
                        exit_modes();
                        entry.set_text("");
                        refresh_list("", false);
                    } else if let Some(window) = window.upgrade() {
                        window.hide();
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::BackSpace
                    if entry.text().is_empty()
                        && (active_submenu.borrow().is_some()
                            || inline_script.borrow().is_some()) =>
                {
                    exit_modes();
                    refresh_list("", false);
                    glib::Propagation::Stop
                }
                gdk::Key::Return | gdk::Key::KP_Enter => {
                    activate_selected();
                    glib::Propagation::Stop
                }
                gdk::Key::Down | gdk::Key::Tab => {
                    if inline_script.borrow().is_some() {
                        if scrolled.is_visible() {
                            move_selection(&list_box, 1);
                        }
                    } else if !scrolled.is_visible() {
                        refresh_list(&entry.text(), true);
                    } else {
                        move_selection(&list_box, 1);
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::Up => {
                    move_selection(&list_box, -1);
                    glib::Propagation::Stop
                }
                gdk::Key::j | gdk::Key::n if ctrl => {
                    if inline_script.borrow().is_some() {
                        if scrolled.is_visible() {
                            move_selection(&list_box, 1);
                        }
                    } else if !scrolled.is_visible() {
                        refresh_list(&entry.text(), true);
                    } else {
                        move_selection(&list_box, 1);
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::k | gdk::Key::p if ctrl => {
                    move_selection(&list_box, -1);
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
    }
    window.add_controller(key_controller);

    window.connect_is_active_notify(|window| {
        if window.is_visible() && !window.is_active() {
            window.hide();
        }
    });

    window.connect_close_request(|window| {
        window.hide();
        glib::Propagation::Stop
    });

    {
        let entry = entry.clone();
        window.connect_show(move |_| {
            entry.grab_focus();
            if log {
                eprintln!("shown");
            }
        });
    }

    let reindex_pending = Rc::new(Cell::new(false));
    window.connect_hide(move |window| {
        exit_modes();
        entry.set_text("");
        refresh_list("", false);
        if log {
            eprintln!("hidden");
        }

        if !reindex_pending.replace(true) {
            let reindex_pending = Rc::clone(&reindex_pending);
            let catalog = Rc::clone(&catalog);
            let refresh_list = Rc::clone(&refresh_list);
            let entry = entry.clone();
            let scrolled = scrolled.clone();
            let window = window.downgrade();
            glib::idle_add_local_once(move || {
                reindex_pending.set(false);
                let items = build_catalog();
                if log {
                    eprintln!("reindexed {} entries", items.len());
                }
                *catalog.borrow_mut() = items;
                if window.upgrade().is_some_and(|window| window.is_visible()) {
                    refresh_list(&entry.text(), scrolled.is_visible());
                }
            });
        }
    });

    if env::var("NOIR_LAUNCHER_FRAME_TIMING").as_deref() == Ok("1") {
        log_first_presentation(&window);
    }

    window
}

fn log_first_presentation(window: &ApplicationWindow) {
    let mapped_at = Rc::new(Cell::new(0));
    {
        let mapped_at = Rc::clone(&mapped_at);
        window.connect_unmap(move |_| mapped_at.set(0));
    }
    window.connect_map(move |window| {
        let started = glib::monotonic_time();
        mapped_at.set(started);
        let mapped_at = Rc::clone(&mapped_at);
        let first_frame = Cell::new(None);

        window.add_tick_callback(move |_, clock| {
            if mapped_at.get() != started || glib::monotonic_time() - started > 5_000_000 {
                return glib::ControlFlow::Break;
            }
            let current = clock.frame_counter();
            let first = first_frame.get().unwrap_or(current);
            first_frame.set(Some(first));
            let present_time = (first.max(clock.history_start())..current)
                .filter_map(|frame| clock.timings(frame))
                .filter(gdk::FrameTimings::is_complete)
                .map(|timings| timings.presentation_time())
                .find(|&time| time >= started);

            if let Some(time) = present_time {
                eprintln!("first-presented {time}");
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });
}

fn populate_list(list_box: &ListBox, items: &[SearchItem]) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    for item in items {
        let row_box = GtkBox::new(Orientation::Horizontal, 12);
        let icon_slot = CenterBox::new();
        icon_slot.set_size_request(32, 32);
        icon_slot.set_valign(gtk4::Align::Center);
        if let EntryKind::App { icon, .. } = &item.kind {
            let image = app_icon(icon.as_deref(), &list_box.display());
            image.add_css_class("app-icon");
            image.set_valign(gtk4::Align::Center);
            icon_slot.set_center_widget(Some(&image));
        } else if let EntryKind::Emoji { glyph } = &item.kind {
            let label = Label::new(Some(glyph.as_str()));
            label.add_css_class("emoji-glyph");
            label.set_halign(gtk4::Align::Center);
            label.set_valign(gtk4::Align::Center);
            icon_slot.set_center_widget(Some(&label));
        } else if let Some(glyph) = glyph_for(&item.kind) {
            let color = if matches!(item.kind, EntryKind::Calc { .. }) {
                GLYPH_ACCENT
            } else {
                GLYPH_MUTED
            };
            let tile = GtkBox::new(Orientation::Horizontal, 0);
            tile.add_css_class("glyph-tile");
            tile.set_size_request(32, 32);
            tile.set_halign(gtk4::Align::Center);
            tile.set_valign(gtk4::Align::Center);
            let image = glyph_image(glyph, color);
            image.set_halign(gtk4::Align::Center);
            image.set_valign(gtk4::Align::Center);
            image.set_hexpand(true);
            tile.append(&image);
            icon_slot.set_center_widget(Some(&tile));
        }
        let text_line = GtkBox::new(Orientation::Horizontal, 8);
        text_line.set_hexpand(true);

        let title = Label::new(Some(&item.title));
        title.set_xalign(0.0);
        title.set_valign(gtk4::Align::Baseline);
        title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        title.add_css_class("row-title");
        text_line.append(&title);

        if !item.subtitle.is_empty() {
            let sub = Label::new(Some(&item.subtitle));
            sub.set_xalign(0.0);
            sub.set_valign(gtk4::Align::Baseline);
            sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            sub.add_css_class("row-subtitle");
            text_line.append(&sub);
        }

        let category_text = match &item.kind {
            EntryKind::Calc { .. } => "Calculator",
            EntryKind::Copy { .. } => "Copy",
            EntryKind::Emoji { .. } => "Emoji",
            EntryKind::App { .. } => "Application",
            EntryKind::Script { category, .. } => ["Install", "Webapps", "System"]
                .into_iter()
                .find(|known| known.eq_ignore_ascii_case(category))
                .unwrap_or("Script"),
            EntryKind::Submenu { .. } => "Menu",
        };
        let category = Label::new(Some(category_text));
        category.set_width_request(88);
        category.set_xalign(1.0);
        category.set_valign(gtk4::Align::Center);
        category.add_css_class("row-category");

        row_box.append(&icon_slot);
        row_box.append(&text_line);
        row_box.append(&category);

        let row = ListBoxRow::new();
        row.set_child(Some(&row_box));
        row.add_css_class("result-row");
        if matches!(item.kind, EntryKind::Calc { .. }) {
            row.add_css_class("calc-row");
        }
        list_box.append(&row);
    }

    if let Some(first) = list_box.row_at_index(0) {
        list_box.select_row(Some(&first));
    }
}

fn move_selection(list_box: &ListBox, delta: i32) {
    let current = list_box.selected_row().map(|r| r.index()).unwrap_or(0);
    let next = (current + delta).max(0);
    if let Some(row) = list_box.row_at_index(next) {
        list_box.select_row(Some(&row));
        if let (Some(adjustment), Some(bounds)) =
            (list_box.adjustment(), row.compute_bounds(list_box))
        {
            adjustment.clamp_page(
                f64::from(bounds.y()),
                f64::from(bounds.y() + bounds.height()),
            );
        }
    }
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::parse_desktop_entry;

    fn command_line(program: &str, flags: &[&str], environ: &[&str]) -> CommandRequest {
        let mut arguments = vec![OsString::from(program)];
        arguments.extend(flags.iter().map(OsString::from));
        let environ = environ.iter().map(OsString::from).collect::<Vec<_>>();
        inspect_command_line(&arguments, &environ)
    }

    #[test]
    fn plain_toggle_carries_no_initial_query() {
        let request = command_line("noir-launcher", &[], &[]);
        assert!(!request.background);
        assert_eq!(request.initial_query, None);
    }

    #[test]
    fn emoji_request_defaults_to_the_colon_query() {
        let request = command_line("noir-launcher", &["--emoji"], &[]);
        assert!(!request.background);
        assert_eq!(request.initial_query.as_deref(), Some(":"));
    }

    #[test]
    fn launcher_query_from_the_environment_wins_over_the_colon_default() {
        let request = command_line(
            "noir-launcher",
            &["--emoji"],
            &["NOIR_LAUNCHER_QUERY=:smile", "OTHER=1"],
        );
        assert_eq!(request.initial_query.as_deref(), Some(":smile"));
    }

    #[test]
    fn background_request_never_toggles_the_window() {
        let request = command_line("noir-launcher", &["--background"], &[]);
        assert!(request.background);
    }

    #[test]
    fn inline_lines_become_copy_rows_for_the_script() {
        let items = copy_items("Translate", vec!["hola".to_string(), "mundo".to_string()]);
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0].kind,
            EntryKind::Copy {
                text: "hola".to_string()
            }
        );
        assert_eq!(items[0].title, "hola");
        assert_eq!(items[0].subtitle, "Translate");
        assert!(items[0].keywords.is_empty());
    }

    #[test]
    fn desktop_app_metadata_is_searchable() {
        let app = parse_desktop_entry(
            "[Desktop Entry]\nType=Application\nName=Example\nGenericName=Web Browser\nComment=Open pages\nExec=example\nKeywords=internet;www;\n",
        ).unwrap();
        let item = SearchItem::from(app);

        for query in ["INTERNET", "browser", "exam"] {
            assert_eq!(
                rank_items(
                    query,
                    std::slice::from_ref(&item),
                    1,
                    &UsageStore::default()
                )
                .as_slice(),
                std::slice::from_ref(&item)
            );
        }
    }
}
