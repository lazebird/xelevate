use fltk::{
    app,
    button::Button,
    input::SecretInput,
    window::Window,
    prelude::*,
};

pub fn request_password() -> Option<String> {
    let app = app::App::default();
    let mut wind = Window::default()
        .with_size(300, 150)
        .with_label("权限请求")
        .center_screen();
    
    let mut input = SecretInput::new(20, 40, 260, 30, "请输入 sudo 密码:");
    input.set_align(fltk::enums::Align::TopLeft);
    
    let mut btn = Button::new(100, 100, 100, 30, "确认");
    
    wind.end();
    wind.show();
    
    // 支持按键处理
    let password = std::rc::Rc::new(std::cell::RefCell::new(None));
    
    let confirm_fn = {
        let p_clone = password.clone();
        let input = input.clone();
        move || {
            *p_clone.borrow_mut() = Some(input.value());
            app::quit();
        }
    };

    let confirm_fn_ptr = std::rc::Rc::new(confirm_fn);
    let confirm_fn_cloned = confirm_fn_ptr.clone();
    
    btn.set_callback(move |_| {
        confirm_fn_cloned();
    });

    wind.handle(move |_, ev| {
        match ev {
            fltk::enums::Event::KeyUp => {
                match app::event_key() {
                    fltk::enums::Key::Enter => {
                        confirm_fn_ptr();
                        true
                    }
                    fltk::enums::Key::Escape => {
                        app::quit();
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    });
    
    app.run().ok();
    let res = password.borrow().clone();
    res
}
