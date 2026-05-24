use tauri::Manager;
use tauri::tray::{TrayIconBuilder};
use tauri::menu::{Menu, MenuItem};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn start_window_drag(window: tauri::Window) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_global_mouse_position() -> Result<(f64, f64), String> {
    #[cfg(target_os = "macos")]
    {
        use cocoa::foundation::NSPoint;
        use objc::{class, msg_send, sel, sel_impl};
        
        unsafe {
            let nsevent_class = class!(NSEvent);
            let mouse_location: NSPoint = msg_send![nsevent_class, mouseLocation];
            // NSEvent.mouseLocation 返回的是以左上角为原点的屏幕坐标
            Ok((mouse_location.x, mouse_location.y))
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        
        unsafe {
            let mut point = POINT::default();
            match GetCursorPos(&mut point) {
                Ok(_) => Ok((point.x as f64, point.y as f64)),
                Err(e) => Err(format!("Failed to get cursor position: {}", e))
            }
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        Err("Linux global mouse position not yet implemented".to_string())
    }
}

#[tauri::command]
fn resize_window_to_content(window: tauri::Window, scale: f64) -> Result<(), String> {
    // Tater 宠物的原始尺寸（从 codexPetAtlas 获取）
    let base_width = 490.0;  // 基础宽度（像素）
    let base_height = 560.0; // 基础高度（像素）
    
    // 根据缩放比例计算新尺寸
    let new_width = (base_width * scale).round() as u32;
    let new_height = (base_height * scale).round() as u32;
    
    window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
        width: new_width,
        height: new_height,
    })).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 创建退出菜单项
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit_i])?;
            
            // 创建系统托盘图标
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, get_global_mouse_position, start_window_drag, resize_window_to_content])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
