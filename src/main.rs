//! Standalone Rust GTK 3 + VTE 2.91 terminal launcher for Google Antigravity CLI.

mod ffi;

use std::env;
use std::ffi::{CStr, CString};
use std::os::raw::{c_int, c_uint, c_void};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::ptr;
use std::sync::OnceLock;

use ffi::{
    connect_signal, init_libs, libs, GdkRGBA, GDK_CONTROL_MASK, GDK_SHIFT_MASK,
    GTK_POLICY_AUTOMATIC, GTK_POLICY_NEVER, G_APPLICATION_NON_UNIQUE, G_SPAWN_DEFAULT,
    VTE_FORMAT_TEXT, VTE_PTY_DEFAULT,
};

const APP_ID: &str = "dev.local.AntigravityCLI";
const APP_TITLE: &str = "Google Antigravity CLI";
const VERSION: &str = env!("CARGO_PKG_VERSION");

const BREEZE_DARK_PALETTE: [&str; 16] = [
    "#232627", "#ed1515", "#11d116", "#f67400",
    "#1d99f3", "#9b59b6", "#1abc9c", "#fcfcfc",
    "#7f8c8d", "#c0392b", "#1cdc9a", "#fdbc4b",
    "#3daee9", "#8e44ad", "#16a085", "#ffffff",
];

static WORKDIR: OnceLock<String> = OnceLock::new();

fn cstr(s: &str) -> CString {
    CString::new(s).expect("string must not contain interior NUL")
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn expand_tilde(path: &str) -> PathBuf {
    if path == "~" {
        return home_dir();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(path)
}

fn resolve_workdir(cli_workdir: Option<&str>) -> String {
    let env_workdir = env::var("ANTIGRAVITY_WORKDIR").ok();
    for candidate in [cli_workdir, env_workdir.as_deref()] {
        if let Some(raw) = candidate {
            if !raw.is_empty() {
                let expanded = expand_tilde(raw);
                if expanded.is_dir() {
                    return expanded.to_string_lossy().into_owned();
                }
            }
        }
    }
    home_dir().to_string_lossy().into_owned()
}

fn find_in_path(binary: &str) -> Option<String> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

fn resolve_shell_argv() -> Vec<String> {
    let shell = env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| find_in_path("bash"))
        .unwrap_or_else(|| String::from("/bin/sh"));

    let cmd = env::var("ANTIGRAVITY_CMD")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| String::from("agy"));

    let shell_name = Path::new(&shell)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");

    let flags = if matches!(shell_name, "bash" | "zsh" | "fish") {
        "-lic"
    } else {
        "-lc"
    };

    vec![shell, String::from(flags), cmd]
}

fn parse_rgba(hex_color: &str) -> GdkRGBA {
    let mut color = GdkRGBA::default();
    let spec = cstr(hex_color);
    unsafe {
        (libs().gdk_rgba_parse)(&mut color, spec.as_ptr());
    }
    color
}

fn configure_kde_backend() {
    if env::var_os("GDK_BACKEND").is_some() {
        return;
    }
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let display = env::var("DISPLAY").unwrap_or_default();
    if desktop.to_ascii_uppercase().contains("KDE") && !display.is_empty() {
        // Keep KDE taskbar icon matching reliable on XWayland/X11 when GDK_BACKEND is unset.
        env::set_var("GDK_BACKEND", "x11");
    }
}

fn icon_path() -> PathBuf {
    home_dir()
        .join(".local")
        .join("share")
        .join("icons")
        .join("hicolor")
        .join("scalable")
        .join("apps")
        .join(format!("{APP_ID}.svg"))
}

unsafe extern "C" fn on_child_exited(_term: *mut c_void, _status: c_int, window: *mut c_void) {
    (libs().gtk_window_close)(window);
}

unsafe extern "C" fn on_menu_copy(_item: *mut c_void, term: *mut c_void) {
    (libs().vte_terminal_copy_clipboard_format)(term, VTE_FORMAT_TEXT);
}

unsafe extern "C" fn on_menu_paste(_item: *mut c_void, term: *mut c_void) {
    (libs().vte_terminal_paste_clipboard)(term);
}

unsafe extern "C" fn on_key_press(
    term: *mut c_void,
    event: *const c_void,
    window: *mut c_void,
) -> c_int {
    let mut state: c_uint = 0;
    let mut keyval: c_uint = 0;
    if (libs().gdk_event_get_state)(event, &mut state) == 0
        || (libs().gdk_event_get_keyval)(event, &mut keyval) == 0
    {
        return 0;
    }

    let ctrl = (state & GDK_CONTROL_MASK) != 0;
    let shift = (state & GDK_SHIFT_MASK) != 0;

    let name_ptr = (libs().gdk_keyval_name)(keyval);
    if name_ptr.is_null() {
        return 0;
    }
    let key = CStr::from_ptr(name_ptr).to_string_lossy();

    if ctrl && shift && matches!(key.as_ref(), "N" | "n") {
        let app = (libs().gtk_window_get_application)(window);
        if !app.is_null() {
            create_window(app);
        }
        return 1;
    }
    if ctrl && shift && matches!(key.as_ref(), "C" | "c") {
        (libs().vte_terminal_copy_clipboard_format)(term, VTE_FORMAT_TEXT);
        return 1;
    }
    if ctrl && shift && matches!(key.as_ref(), "V" | "v") {
        (libs().vte_terminal_paste_clipboard)(term);
        return 1;
    }
    if ctrl && matches!(key.as_ref(), "plus" | "equal" | "KP_Add") {
        let next = ((libs().vte_terminal_get_font_scale)(term) + 0.1).min(3.0);
        (libs().vte_terminal_set_font_scale)(term, next);
        return 1;
    }
    if ctrl && matches!(key.as_ref(), "minus" | "KP_Subtract") {
        let next = ((libs().vte_terminal_get_font_scale)(term) - 0.1).max(0.5);
        (libs().vte_terminal_set_font_scale)(term, next);
        return 1;
    }
    if ctrl && matches!(key.as_ref(), "0" | "KP_0") {
        (libs().vte_terminal_set_font_scale)(term, 1.0);
        return 1;
    }

    0
}

unsafe extern "C" fn on_button_press(
    term: *mut c_void,
    event: *const c_void,
    _user_data: *mut c_void,
) -> c_int {
    let mut button: c_uint = 0;
    if (libs().gdk_event_get_button)(event, &mut button) == 0 || button != 3 {
        return 0;
    }

    let l = libs();
    let menu = (l.gtk_menu_new)();

    let copy_label = cstr("Copy");
    let item_copy = (l.gtk_menu_item_new_with_label)(copy_label.as_ptr());
    let has_selection = (l.vte_terminal_get_has_selection)(term);
    (l.gtk_widget_set_sensitive)(item_copy, has_selection);
    let sig_activate = cstr("activate");
    connect_signal(
        item_copy,
        &sig_activate,
        on_menu_copy as *const c_void,
        term,
    );

    let paste_label = cstr("Paste");
    let item_paste = (l.gtk_menu_item_new_with_label)(paste_label.as_ptr());
    connect_signal(
        item_paste,
        &sig_activate,
        on_menu_paste as *const c_void,
        term,
    );

    (l.gtk_menu_shell_append)(menu, item_copy);
    (l.gtk_menu_shell_append)(menu, item_paste);
    (l.gtk_widget_show_all)(menu);
    (l.gtk_menu_popup_at_pointer)(menu, event);
    1
}

unsafe fn set_window_icon(window: *mut c_void) {
    let l = libs();
    let app_id_c = cstr(APP_ID);
    let fallback_c = cstr("utilities-terminal");
    let path = icon_path();

    if path.exists() {
        let path_c = cstr(&path.to_string_lossy());
        let mut err: *mut c_void = ptr::null_mut();
        let ok = (l.gtk_window_set_icon_from_file)(window, path_c.as_ptr(), &mut err);
        if !err.is_null() {
            (l.g_error_free)(err);
        }
        if ok != 0 {
            return;
        }
    }

    let theme = (l.gtk_icon_theme_get_default)();
    if !theme.is_null() && (l.gtk_icon_theme_has_icon)(theme, app_id_c.as_ptr()) != 0 {
        (l.gtk_window_set_icon_name)(window, app_id_c.as_ptr());
    } else {
        (l.gtk_window_set_icon_name)(window, fallback_c.as_ptr());
    }
}

unsafe fn create_window(app: *mut c_void) {
    let l = libs();
    let window = (l.gtk_application_window_new)(app);

    let title_c = cstr(APP_TITLE);
    let app_id_c = cstr(APP_ID);
    (l.gtk_window_set_title)(window, title_c.as_ptr());
    (l.gtk_window_set_default_size)(window, 1080, 680);
    (l.gtk_window_set_wmclass)(window, app_id_c.as_ptr(), app_id_c.as_ptr());
    set_window_icon(window);

    let term = (l.vte_terminal_new)();
    (l.vte_terminal_set_scrollback_lines)(term, 10000);
    (l.vte_terminal_set_audible_bell)(term, 0);

    let font_c = cstr("Monospace 11");
    let font_desc = (l.pango_font_description_from_string)(font_c.as_ptr());
    if !font_desc.is_null() {
        (l.vte_terminal_set_font)(term, font_desc);
        (l.pango_font_description_free)(font_desc);
    }

    let fg = parse_rgba("#eff0f1");
    let bg = parse_rgba("#1b1e20");
    let palette: Vec<GdkRGBA> = BREEZE_DARK_PALETTE.iter().map(|c| parse_rgba(c)).collect();
    (l.vte_terminal_set_colors)(term, &fg, &bg, palette.as_ptr(), palette.len());

    let scrolled = (l.gtk_scrolled_window_new)(ptr::null_mut(), ptr::null_mut());
    (l.gtk_scrolled_window_set_policy)(scrolled, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
    (l.gtk_container_add)(scrolled, term);
    (l.gtk_container_add)(window, scrolled);

    let sig_child_exited = cstr("child-exited");
    let sig_key_press = cstr("key-press-event");
    let sig_button_press = cstr("button-press-event");

    connect_signal(
        term,
        &sig_child_exited,
        on_child_exited as *const c_void,
        window,
    );
    connect_signal(term, &sig_key_press, on_key_press as *const c_void, window);
    connect_signal(
        term,
        &sig_button_press,
        on_button_press as *const c_void,
        ptr::null_mut(),
    );

    let workdir = WORKDIR
        .get()
        .cloned()
        .unwrap_or_else(|| resolve_workdir(None));
    let workdir_c = cstr(&workdir);

    let argv_strings = resolve_shell_argv();
    let argv_cstrings: Vec<CString> = argv_strings.iter().map(|s| cstr(s)).collect();
    let mut argv_ptrs: Vec<*const std::os::raw::c_char> =
        argv_cstrings.iter().map(|s| s.as_ptr()).collect();
    argv_ptrs.push(ptr::null());

    (l.vte_terminal_spawn_async)(
        term,
        VTE_PTY_DEFAULT,
        workdir_c.as_ptr(),
        argv_ptrs.as_ptr(),
        ptr::null(),
        G_SPAWN_DEFAULT,
        ptr::null(),
        ptr::null_mut(),
        ptr::null(),
        -1,
        ptr::null_mut(),
        ptr::null(),
        ptr::null_mut(),
    );

    (l.gtk_widget_show_all)(window);
    (l.gtk_window_present)(window);
}

unsafe extern "C" fn on_activate(app: *mut c_void, _user_data: *mut c_void) {
    create_window(app);
}

fn print_help() {
    println!(
        "{APP_TITLE} ({VERSION})\n\
        \n\
        Usage: antigravity-cli-app [OPTIONS]\n\
        \n\
        Options:\n  \
          --workdir <DIR>   Working directory to launch the CLI in (overrides ANTIGRAVITY_WORKDIR)\n  \
          -V, --version     Print version information\n  \
          -h, --help        Print help"
    );
}

fn parse_args() -> Result<Option<String>, i32> {
    let mut cli_workdir: Option<String> = None;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Err(0);
            }
            "-V" | "--version" => {
                println!("antigravity-cli-app {VERSION}");
                return Err(0);
            }
            "--workdir" => {
                let Some(val) = args.next() else {
                    eprintln!("Error: --workdir requires a directory argument.");
                    return Err(2);
                };
                cli_workdir = Some(val);
            }
            _ if arg.starts_with("--workdir=") => {
                let val = &arg["--workdir=".len()..];
                if val.is_empty() {
                    eprintln!("Error: --workdir= requires a non-empty directory.");
                    return Err(2);
                }
                cli_workdir = Some(val.to_string());
            }
            other => {
                eprintln!("Unknown option: {other}\nRun with --help for usage.");
                return Err(2);
            }
        }
    }

    Ok(cli_workdir)
}

fn main() -> ExitCode {
    let cli_workdir = match parse_args() {
        Ok(dir) => dir,
        Err(code) => return ExitCode::from(code as u8),
    };

    let workdir = resolve_workdir(cli_workdir.as_deref());
    let _ = WORKDIR.set(workdir);

    configure_kde_backend();

    if let Err(err) = init_libs() {
        eprintln!(
            "Error: {err}\nPlease install GTK 3 and VTE 2.91 runtime libraries for your distribution."
        );
        return ExitCode::from(1);
    }

    unsafe {
        let l = libs();
        let app_id_c = cstr(APP_ID);
        let app = (l.gtk_application_new)(app_id_c.as_ptr(), G_APPLICATION_NON_UNIQUE);
        if app.is_null() {
            eprintln!("Error: failed to initialize GtkApplication.");
            return ExitCode::from(1);
        }

        let sig_activate = cstr("activate");
        connect_signal(app, &sig_activate, on_activate as *const c_void, ptr::null_mut());

        let status = (l.g_application_run)(app, 0, ptr::null_mut());
        (l.g_object_unref)(app);

        ExitCode::from((status & 0xff) as u8)
    }
}
