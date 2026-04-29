#![windows_subsystem = "windows"]

const TITLE: &str = "fltk-bin - custom library";

fn main() {
    
    if xelevate_fltk::should_elevate() && !xelevate::is_elevated() {
        let exe = xelevate_fltk::get_exe_path();
        if let Err(e) = xelevate::elevate(&exe) {
            xelevate_fltk::show_error("Elevation Error", &e.to_string());
            return;
        }
    }

    xelevate_fltk::run(TITLE);
}
