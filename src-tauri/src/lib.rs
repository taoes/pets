use tauri::Manager;
use tauri::tray::{TrayIconBuilder};
use tauri::menu::{Menu, MenuItem, Submenu, PredefinedMenuItem};
use tauri::Emitter;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn move_window_with_animation(
    window: tauri::Window,
    app_handle: tauri::AppHandle,
    delta_x: f64,
    delta_y: f64,
    corner: Option<String>,
) -> Result<String, String> {
    // 如果指定了角落，直接移动到该角落
    if let Some(corner_name) = corner {
        return move_to_corner_internal(window, app_handle, &corner_name);
    }
    
    // 否则执行常规的增量移动
    
    // 获取当前窗口位置（物理像素坐标）
    let current_pos = window.outer_position().map_err(|e| e.to_string())?;
    
    // 获取显示器信息和窗口尺寸
    let monitor = window.current_monitor().map_err(|e| e.to_string())?;
    let window_size = window.outer_size().map_err(|e| e.to_string())?;
    
    match monitor {
        Some(monitor) => {
            let monitor_size = monitor.size();
            
            // 计算新位置（使用物理像素）
            let mut new_x = current_pos.x as f64 + delta_x;
            let mut new_y = current_pos.y as f64 + delta_y;
            
            // 边界检测 - 确保窗口不会移出屏幕（使用物理像素）
            let min_x = 0.0;
            let max_x = monitor_size.width as f64 - window_size.width as f64;
            let min_y = 0.0;
            let max_y = monitor_size.height as f64 - window_size.height as f64;
            
            // 限制在边界内
            new_x = new_x.max(min_x).min(max_x);
            new_y = new_y.max(min_y).min(max_y);
            
            // 检查是否真的移动了（如果没有移动，可能是到达边界）
            let actual_delta_x = new_x - current_pos.x as f64;
            let actual_delta_y = new_y - current_pos.y as f64;
            
            // 设置新位置（使用物理像素坐标）
            window.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                x: new_x as i32,
                y: new_y as i32,
            })).map_err(|e| e.to_string())?;
            
            // 判断移动方向并确定动画状态
            let animation = if actual_delta_y < -5.0 {
                // 向上移动 - 跳跃
                "jumping"
            } else if actual_delta_x > 5.0 {
                // 向右移动 - 向右奔跑
                "running-right"
            } else if actual_delta_x < -5.0 {
                // 向左移动 - 向左奔跑
                "running-left"
            } else {
                // 没有明显移动或向下移动 - 保持空闲
                "idle"
            };
            
            // 通过事件向前端发送动画状态
            app_handle.emit("pet-animation-change", animation).map_err(|e| e.to_string())?;
            
            Ok(animation.to_string())
        }
        None => {
            // 如果没有检测到显示器，仍然尝试移动但不做边界检测
            let new_x = current_pos.x as f64 + delta_x;
            let new_y = current_pos.y as f64 + delta_y;
            
            window.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                x: new_x as i32,
                y: new_y as i32,
            })).map_err(|e| e.to_string())?;
            
            let animation = if delta_y < -5.0 {
                "jumping"
            } else if delta_x > 5.0 {
                "running-right"
            } else if delta_x < -5.0 {
                "running-left"
            } else {
                "idle"
            };
            
            app_handle.emit("pet-animation-change", animation).map_err(|e| e.to_string())?;
            
            Ok(animation.to_string())
        }
    }
}

/// 内部函数：移动到角落并触发动画
fn move_to_corner_internal(window: tauri::Window, app_handle: tauri::AppHandle, corner: &str) -> Result<String, String> {
    // 获取主显示器的尺寸
    let monitor = window.current_monitor().map_err(|e| e.to_string())?;
    
    match monitor {
        Some(monitor) => {
            let monitor_size = monitor.size();
            let window_size = window.outer_size().map_err(|e| e.to_string())?;
            
            // 根据角落名称计算目标位置
            let (target_x, target_y) = match corner {
                "top-left" => (0.0, 0.0),
                "top-right" => (monitor_size.width as f64 - window_size.width as f64, 0.0),
                "bottom-left" => (0.0, monitor_size.height as f64 - window_size.height as f64),
                "bottom-right" => (
                    monitor_size.width as f64 - window_size.width as f64,
                    monitor_size.height as f64 - window_size.height as f64,
                ),
                _ => return Err(format!("Unknown corner: {}", corner)),
            };
            
            // 设置窗口位置
            window.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                x: target_x as i32,
                y: target_y as i32,
            })).map_err(|e| e.to_string())?;
            
            // 触发跳跃动画（移动到角落时）
            app_handle.emit("pet-animation-change", "jumping").map_err(|e| e.to_string())?;
            
            Ok("jumping".to_string())
        }
        None => Err("No monitor found".to_string()),
    }
}

#[tauri::command]
fn move_to_corner(window: tauri::WebviewWindow, corner: &str) -> Result<(), String> {
    // 获取主显示器的尺寸
    let monitor = window.current_monitor().map_err(|e| e.to_string())?;
    
    match monitor {
        Some(monitor) => {
            let monitor_size = monitor.size();
            let window_size = window.outer_size().map_err(|e| e.to_string())?;
            
            // 根据角落名称计算目标位置
            let (target_x, target_y) = match corner {
                "top-left" => (0.0, 0.0),
                "top-right" => (monitor_size.width as f64 - window_size.width as f64, 0.0),
                "bottom-left" => (0.0, monitor_size.height as f64 - window_size.height as f64),
                "bottom-right" => (
                    monitor_size.width as f64 - window_size.width as f64,
                    monitor_size.height as f64 - window_size.height as f64,
                ),
                _ => return Err(format!("Unknown corner: {}", corner)),
            };
            
            // 设置窗口位置
            window.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                x: target_x as i32,
                y: target_y as i32,
            })).map_err(|e| e.to_string())?;
            
            Ok(())
        }
        None => Err("No monitor found".to_string()),
    }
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
            // 创建移动到角落的子菜单项（带快捷键）
            let move_top_left_i = MenuItem::with_id(app, "move-top-left", "左上角 (Ctrl+↑)", true, Some("Ctrl+Up"))?;
            let move_top_right_i = MenuItem::with_id(app, "move-top-right", "右上角 (Ctrl+→)", true, Some("Ctrl+Right"))?;
            let move_bottom_left_i = MenuItem::with_id(app, "move-bottom-left", "左下角 (Ctrl+↓)", true, Some("Ctrl+Down"))?;
            let move_bottom_right_i = MenuItem::with_id(app, "move-bottom-right", "右下角 (Ctrl+←)", true, Some("Ctrl+Left"))?;
            
            // 创建"Move to"子菜单
            let move_submenu = Submenu::with_items(
                app,
                "移动位置",
                true,
                &[
                    &move_top_left_i,
                    &move_top_right_i,
                    &move_bottom_left_i,
                    &move_bottom_right_i,
                ],
            )?;
            
            // 创建关于菜单项
            let about_i = MenuItem::with_id(app, "about", "关于程序", true, None::<&str>)?;
            
            // 创建分隔线
            let separator = PredefinedMenuItem::separator(app)?;
            
            // 创建退出菜单项
            let quit_i = MenuItem::with_id(app, "quit", "退出应用", true, None::<&str>)?;
            
            // 创建主菜单（第一层）
            let menu = Menu::with_items(app, &[
                &move_submenu,
                &about_i,
                &separator,
                &quit_i,
            ])?;
            
            // 加载自定义猫 emoji 托盘图标
            let tray_icon = {
                // 尝试从开发环境源码目录加载猫图标
                let dev_icon_path = std::path::PathBuf::from("src-tauri/icons/cat_128x128.png");
                
                if dev_icon_path.exists() {
                    match tauri::image::Image::from_path(&dev_icon_path) {
                        Ok(icon) => icon,
                        Err(e) => {
                            eprintln!("Failed to load cat icon from path: {}", e);
                            app.default_window_icon().unwrap().clone()
                        }
                    }
                } else {
                    // 如果开发环境路径不存在，使用默认图标
                    app.default_window_icon().unwrap().clone()
                }
            };
            
            // 创建系统托盘图标
            let _tray = TrayIconBuilder::new()
                .icon(tray_icon)
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "quit" => {
                            app.exit(0);
                        }
                        "about" => {
                            // 显示关于对话框
                            if let Some(window) = app.get_webview_window("main") {
                                // 触发前端显示关于对话框
                                if let Err(e) = window.emit("show-about-dialog", ()) {
                                    eprintln!("Failed to emit about dialog event: {}", e);
                                }
                            }
                        }
                        "move-top-left" | "move-top-right" | "move-bottom-left" | "move-bottom-right" => {
                            // 提取角落名称
                            let corner = event.id.as_ref().trim_start_matches("move-");
                            
                            // 获取主窗口并移动
                            if let Some(window) = app.get_webview_window("main") {
                                if let Err(e) = move_to_corner(window, corner) {
                                    eprintln!("Failed to move window: {}", e);
                                }
                            }
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet, 
            get_global_mouse_position, 
            start_window_drag, 
            resize_window_to_content,
            move_window_with_animation
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
