import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import { Pets } from "./Pets";

function App() {
  useEffect(() => {
    const handleMouseDown = (e) => {
      // 只在主按钮点击时触发拖动（左键）
      if (e.button === 0) {
        invoke('start_window_drag').catch(err => {
          console.error('Failed to start window drag:', err);
        });
      }
    };

    // 在整个应用容器上监听 mousedown 事件
    const appShell = document.querySelector('.app-shell');
    if (appShell) {
      appShell.addEventListener('mousedown', handleMouseDown);
    }

    return () => {
      if (appShell) {
        appShell.removeEventListener('mousedown', handleMouseDown);
      }
    };
  }, []);

  return (
    <main className="app-shell">
      <Pets></Pets>
    </main>
  );
}

export default App;