//! Dynamic FFI bindings to system GLib, GObject, Gio, Pango, GDK 3, GTK 3, and VTE 2.91.
//!
//! Loading shared libraries at runtime with `dlopen`/`dlsym` avoids `-devel` package
//! build dependencies across Linux distributions.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::sync::OnceLock;

const RTLD_LAZY: c_int = 0x1;
const RTLD_GLOBAL: c_int = 0x100;

pub const G_APPLICATION_NON_UNIQUE: c_int = 1 << 5;
pub const GTK_POLICY_AUTOMATIC: c_int = 1;
pub const GTK_POLICY_NEVER: c_int = 2;
pub const VTE_PTY_DEFAULT: c_uint = 0;
pub const VTE_FORMAT_TEXT: c_int = 1;
pub const G_SPAWN_DEFAULT: c_uint = 0;
pub const GDK_SHIFT_MASK: c_uint = 1 << 0;
pub const GDK_CONTROL_MASK: c_uint = 1 << 2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GdkRGBA {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

unsafe fn open_lib(names: &[&str]) -> Result<*mut c_void, String> {
    for &name in names {
        let c_name = CString::new(name).map_err(|e| e.to_string())?;
        let _ = dlerror();
        let handle = dlopen(c_name.as_ptr(), RTLD_LAZY | RTLD_GLOBAL);
        if !handle.is_null() {
            return Ok(handle);
        }
    }
    let err = dlerror();
    let detail = if err.is_null() {
        String::from("unknown dlopen error")
    } else {
        CStr::from_ptr(err).to_string_lossy().into_owned()
    };
    Err(format!("Failed to load shared library {:?}: {}", names, detail))
}

unsafe fn load_sym<T>(handle: *mut c_void, name: &str) -> Result<T, String> {
    let c_name = CString::new(name).map_err(|e| e.to_string())?;
    let _ = dlerror();
    let ptr = dlsym(handle, c_name.as_ptr());
    let err = dlerror();
    if !err.is_null() || ptr.is_null() {
        let detail = if err.is_null() {
            String::from("symbol not found")
        } else {
            CStr::from_ptr(err).to_string_lossy().into_owned()
        };
        return Err(format!("Failed to resolve symbol '{}': {}", name, detail));
    }
    Ok(std::mem::transmute_copy(&ptr))
}

pub struct Libs {
    // GLib / GObject / Gio
    pub g_signal_connect_data: unsafe extern "C" fn(
        instance: *mut c_void,
        detailed_signal: *const c_char,
        c_handler: *const c_void,
        data: *mut c_void,
        destroy_data: *const c_void,
        connect_flags: c_uint,
    ) -> c_ulong,
    pub g_object_unref: unsafe extern "C" fn(object: *mut c_void),
    pub g_error_free: unsafe extern "C" fn(error: *mut c_void),
    pub g_application_run: unsafe extern "C" fn(
        application: *mut c_void,
        argc: c_int,
        argv: *mut *mut c_char,
    ) -> c_int,

    // Pango
    pub pango_font_description_from_string:
        unsafe extern "C" fn(str: *const c_char) -> *mut c_void,
    pub pango_font_description_free: unsafe extern "C" fn(desc: *mut c_void),

    // GDK 3
    pub gdk_rgba_parse: unsafe extern "C" fn(rgba: *mut GdkRGBA, spec: *const c_char) -> c_int,
    pub gdk_keyval_name: unsafe extern "C" fn(keyval: c_uint) -> *const c_char,
    pub gdk_event_get_keyval:
        unsafe extern "C" fn(event: *const c_void, keyval: *mut c_uint) -> c_int,
    pub gdk_event_get_state:
        unsafe extern "C" fn(event: *const c_void, state: *mut c_uint) -> c_int,
    pub gdk_event_get_button:
        unsafe extern "C" fn(event: *const c_void, button: *mut c_uint) -> c_int,

    // GTK 3
    pub gtk_application_new:
        unsafe extern "C" fn(application_id: *const c_char, flags: c_int) -> *mut c_void,
    pub gtk_application_window_new: unsafe extern "C" fn(application: *mut c_void) -> *mut c_void,
    pub gtk_window_set_title: unsafe extern "C" fn(window: *mut c_void, title: *const c_char),
    pub gtk_window_set_default_size:
        unsafe extern "C" fn(window: *mut c_void, width: c_int, height: c_int),
    pub gtk_window_set_wmclass: unsafe extern "C" fn(
        window: *mut c_void,
        wmclass_name: *const c_char,
        wmclass_class: *const c_char,
    ),
    pub gtk_window_set_icon_from_file: unsafe extern "C" fn(
        window: *mut c_void,
        filename: *const c_char,
        err: *mut *mut c_void,
    ) -> c_int,
    pub gtk_window_set_icon_name: unsafe extern "C" fn(window: *mut c_void, name: *const c_char),
    pub gtk_window_close: unsafe extern "C" fn(window: *mut c_void),
    pub gtk_window_present: unsafe extern "C" fn(window: *mut c_void),
    pub gtk_window_get_application: unsafe extern "C" fn(window: *mut c_void) -> *mut c_void,
    pub gtk_icon_theme_get_default: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_icon_theme_has_icon:
        unsafe extern "C" fn(icon_theme: *mut c_void, icon_name: *const c_char) -> c_int,
    pub gtk_scrolled_window_new:
        unsafe extern "C" fn(hadjustment: *mut c_void, vadjustment: *mut c_void) -> *mut c_void,
    pub gtk_scrolled_window_set_policy: unsafe extern "C" fn(
        scrolled_window: *mut c_void,
        hscrollbar_policy: c_int,
        vscrollbar_policy: c_int,
    ),
    pub gtk_container_add: unsafe extern "C" fn(container: *mut c_void, widget: *mut c_void),
    pub gtk_widget_show_all: unsafe extern "C" fn(widget: *mut c_void),
    pub gtk_widget_set_sensitive: unsafe extern "C" fn(widget: *mut c_void, sensitive: c_int),
    pub gtk_menu_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_menu_item_new_with_label:
        unsafe extern "C" fn(label: *const c_char) -> *mut c_void,
    pub gtk_menu_shell_append: unsafe extern "C" fn(menu_shell: *mut c_void, child: *mut c_void),
    pub gtk_menu_popup_at_pointer:
        unsafe extern "C" fn(menu: *mut c_void, trigger_event: *const c_void),

    // VTE 2.91
    pub vte_terminal_new: unsafe extern "C" fn() -> *mut c_void,
    pub vte_terminal_set_scrollback_lines:
        unsafe extern "C" fn(terminal: *mut c_void, lines: c_long),
    pub vte_terminal_set_audible_bell:
        unsafe extern "C" fn(terminal: *mut c_void, is_audible: c_int),
    pub vte_terminal_set_font:
        unsafe extern "C" fn(terminal: *mut c_void, font_desc: *const c_void),
    pub vte_terminal_set_colors: unsafe extern "C" fn(
        terminal: *mut c_void,
        foreground: *const GdkRGBA,
        background: *const GdkRGBA,
        palette: *const GdkRGBA,
        palette_size: usize,
    ),
    pub vte_terminal_spawn_async: unsafe extern "C" fn(
        terminal: *mut c_void,
        pty_flags: c_uint,
        working_directory: *const c_char,
        argv: *const *const c_char,
        envv: *const *const c_char,
        spawn_flags: c_uint,
        child_setup: *const c_void,
        child_setup_data: *mut c_void,
        child_setup_data_destroy: *const c_void,
        timeout: c_int,
        cancellable: *mut c_void,
        callback: *const c_void,
        user_data: *mut c_void,
    ),
    pub vte_terminal_copy_clipboard_format:
        unsafe extern "C" fn(terminal: *mut c_void, format: c_int),
    pub vte_terminal_paste_clipboard: unsafe extern "C" fn(terminal: *mut c_void),
    pub vte_terminal_get_has_selection: unsafe extern "C" fn(terminal: *mut c_void) -> c_int,
    pub vte_terminal_get_font_scale: unsafe extern "C" fn(terminal: *mut c_void) -> f64,
    pub vte_terminal_set_font_scale: unsafe extern "C" fn(terminal: *mut c_void, scale: f64),
}

// All GTK/VTE calls happen exclusively on the main thread.
unsafe impl Send for Libs {}
unsafe impl Sync for Libs {}

impl Libs {
    fn load() -> Result<Self, String> {
        unsafe {
            let glib = open_lib(&["libglib-2.0.so.0", "libglib-2.0.so"])?;
            let gobject = open_lib(&["libgobject-2.0.so.0", "libgobject-2.0.so"])?;
            let gio = open_lib(&["libgio-2.0.so.0", "libgio-2.0.so"])?;
            let pango = open_lib(&["libpango-1.0.so.0", "libpango-1.0.so"])?;
            let gdk = open_lib(&["libgdk-3.so.0", "libgdk-3.so"])?;
            let gtk = open_lib(&["libgtk-3.so.0", "libgtk-3.so"])?;
            let vte = open_lib(&["libvte-2.91.so.0", "libvte-2.91.so"])?;

            Ok(Self {
                g_signal_connect_data: load_sym(gobject, "g_signal_connect_data")?,
                g_object_unref: load_sym(gobject, "g_object_unref")?,
                g_error_free: load_sym(glib, "g_error_free")?,
                g_application_run: load_sym(gio, "g_application_run")?,

                pango_font_description_from_string: load_sym(
                    pango,
                    "pango_font_description_from_string",
                )?,
                pango_font_description_free: load_sym(pango, "pango_font_description_free")?,

                gdk_rgba_parse: load_sym(gdk, "gdk_rgba_parse")?,
                gdk_keyval_name: load_sym(gdk, "gdk_keyval_name")?,
                gdk_event_get_keyval: load_sym(gdk, "gdk_event_get_keyval")?,
                gdk_event_get_state: load_sym(gdk, "gdk_event_get_state")?,
                gdk_event_get_button: load_sym(gdk, "gdk_event_get_button")?,

                gtk_application_new: load_sym(gtk, "gtk_application_new")?,
                gtk_application_window_new: load_sym(gtk, "gtk_application_window_new")?,
                gtk_window_set_title: load_sym(gtk, "gtk_window_set_title")?,
                gtk_window_set_default_size: load_sym(gtk, "gtk_window_set_default_size")?,
                gtk_window_set_wmclass: load_sym(gtk, "gtk_window_set_wmclass")?,
                gtk_window_set_icon_from_file: load_sym(gtk, "gtk_window_set_icon_from_file")?,
                gtk_window_set_icon_name: load_sym(gtk, "gtk_window_set_icon_name")?,
                gtk_window_close: load_sym(gtk, "gtk_window_close")?,
                gtk_window_present: load_sym(gtk, "gtk_window_present")?,
                gtk_window_get_application: load_sym(gtk, "gtk_window_get_application")?,
                gtk_icon_theme_get_default: load_sym(gtk, "gtk_icon_theme_get_default")?,
                gtk_icon_theme_has_icon: load_sym(gtk, "gtk_icon_theme_has_icon")?,
                gtk_scrolled_window_new: load_sym(gtk, "gtk_scrolled_window_new")?,
                gtk_scrolled_window_set_policy: load_sym(gtk, "gtk_scrolled_window_set_policy")?,
                gtk_container_add: load_sym(gtk, "gtk_container_add")?,
                gtk_widget_show_all: load_sym(gtk, "gtk_widget_show_all")?,
                gtk_widget_set_sensitive: load_sym(gtk, "gtk_widget_set_sensitive")?,
                gtk_menu_new: load_sym(gtk, "gtk_menu_new")?,
                gtk_menu_item_new_with_label: load_sym(gtk, "gtk_menu_item_new_with_label")?,
                gtk_menu_shell_append: load_sym(gtk, "gtk_menu_shell_append")?,
                gtk_menu_popup_at_pointer: load_sym(gtk, "gtk_menu_popup_at_pointer")?,

                vte_terminal_new: load_sym(vte, "vte_terminal_new")?,
                vte_terminal_set_scrollback_lines: load_sym(
                    vte,
                    "vte_terminal_set_scrollback_lines",
                )?,
                vte_terminal_set_audible_bell: load_sym(vte, "vte_terminal_set_audible_bell")?,
                vte_terminal_set_font: load_sym(vte, "vte_terminal_set_font")?,
                vte_terminal_set_colors: load_sym(vte, "vte_terminal_set_colors")?,
                vte_terminal_spawn_async: load_sym(vte, "vte_terminal_spawn_async")?,
                vte_terminal_copy_clipboard_format: load_sym(
                    vte,
                    "vte_terminal_copy_clipboard_format",
                )?,
                vte_terminal_paste_clipboard: load_sym(vte, "vte_terminal_paste_clipboard")?,
                vte_terminal_get_has_selection: load_sym(vte, "vte_terminal_get_has_selection")?,
                vte_terminal_get_font_scale: load_sym(vte, "vte_terminal_get_font_scale")?,
                vte_terminal_set_font_scale: load_sym(vte, "vte_terminal_set_font_scale")?,
            })
        }
    }
}

static LIBS: OnceLock<Libs> = OnceLock::new();

pub fn init_libs() -> Result<&'static Libs, String> {
    if let Some(libs) = LIBS.get() {
        return Ok(libs);
    }
    let loaded = Libs::load()?;
    let _ = LIBS.set(loaded);
    Ok(LIBS.get().expect("LIBS initialized"))
}

pub fn libs() -> &'static Libs {
    LIBS.get().expect("LIBS must be initialized before use")
}

pub unsafe fn connect_signal(
    instance: *mut c_void,
    signal: &CStr,
    handler: *const c_void,
    user_data: *mut c_void,
) {
    (libs().g_signal_connect_data)(
        instance,
        signal.as_ptr(),
        handler,
        user_data,
        std::ptr::null(),
        0,
    );
}
