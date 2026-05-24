import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  PetWidget,
  codexPetAtlas,
  usePetController
} from "codex-pets-react";

export function Pets() {
  const [showAbout, setShowAbout] = useState(false);
  const SCALE = 0.75; // 宠物缩放比例 (tater)
  
  const { pet, petDispatch } = usePetController({
    initialState: {
      animation: { name: "idle", mode: "loop" },
      pin: "bottom-right"
    },
    defaultAnimation: "idle",
    waitingAnimation: "waiting",
    waitingAfterMs: 6000
  });

  // 根据宠物缩放比例调整窗口大小
  useEffect(() => {
    invoke('resize_window_to_content', { scale: SCALE })
      .catch(err => console.error('Failed to resize window:', err));
  }, []);

  // 监听显示关于对话框的事件
  useEffect(() => {
    const unlisten = listen('show-about-dialog', () => {
      setShowAbout(true);
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  // 监听 Rust 后端发送的动画变化事件
  useEffect(() => {
    const unlisten = listen('pet-animation-change', (event) => {
      const animation = event.payload;
      if (animation === 'jumping') {
        // 跳跃动画播放一次后回到 idle
        petDispatch({
          type: 'animation.play',
          animation: 'jumping',
          mode: 'once',
          then: 'idle'
        });
      } else if (animation === 'running-left' || animation === 'running-right') {
        // 跑步动画
        petDispatch({
          type: 'animation.set',
          animation: animation
        });
        // 1秒后回到 idle
        setTimeout(() => {
          petDispatch({
            type: 'animation.set',
            animation: 'idle'
          });
        }, 1000);
      } else {
        petDispatch({
          type: 'animation.set',
          animation: animation
        });
      }
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, [petDispatch]);

  // 键盘事件处理
  useEffect(() => {
    const handleKeyDown = async (event) => {
      // 忽略在输入框中的按键
      if (event.target.tagName === 'INPUT' || event.target.tagName === 'TEXTAREA') {
        return;
      }

      const MOVE_DISTANCE = 20; // 每次移动的像素距离

      // 处理方向键移动
      if (!event.ctrlKey && !event.metaKey) {
        let deltaX = 0;
        let deltaY = 0;
        let direction = null;

        switch (event.key) {
          case 'ArrowUp':
            deltaY = -MOVE_DISTANCE;
            direction = 'up';
            break;
          case 'ArrowDown':
            deltaY = MOVE_DISTANCE;
            break;
          case 'ArrowLeft':
            deltaX = -MOVE_DISTANCE;
            direction = 'left';
            break;
          case 'ArrowRight':
            deltaX = MOVE_DISTANCE;
            direction = 'right';
            break;
          default:
            return;
        }

        event.preventDefault();

        try {
          // 调用 Rust 命令移动窗口并触发动画
          await invoke('move_window_with_animation', {
            deltaX,
            deltaY
          });
        } catch (err) {
          console.error('Failed to move window:', err);
        }
      }
      // 处理 Ctrl + 数字键的特殊动作
      else if ((event.ctrlKey || event.metaKey) && event.key >= '1' && event.key <= '7') {
        event.preventDefault();

        const actions = {
          '1': { animation: 'jumping', label: '跳跃' },
          '2': { animation: 'waving', label: '挥手' },
          '3': { animation: 'failed', label: '伤心' },
          '4': { animation: 'review', label: '思考' },
          '5': { animation: 'running', label: '奔跑' },
          '6': { animation: 'waiting', label: '等待' },
          '7': { animation: 'idle', label: '待机' }
        };

        const action = actions[event.key];
        if (action) {
          console.log(`执行动作: ${action.label}`);
          
          if (action.animation === 'jumping' || action.animation === 'waving' || action.animation === 'failed') {
            // 播放一次的动画
            petDispatch({
              type: 'animation.play',
              animation: action.animation,
              mode: 'once',
              then: 'idle'
            });
          } else {
            // 循环的动画
            petDispatch({
              type: 'animation.set',
              animation: action.animation
            });
          }
        }
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => {
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, [petDispatch]);

  return (
    <div style={{ cursor: 'default', position: 'relative' }}>
      <PetWidget
        src="/pets/ikun/spritesheet.webp"
        atlas={codexPetAtlas}
        animation={pet.animation}
        position={pet.position}
        pin={pet.pin}
        scale={SCALE}
        draggable={false}
        onAction={petDispatch}
      />
      
      {/* 关于对话框 */}
      {showAbout && (
        <div
          style={{
            position: 'absolute',
            top: '50%',
            left: '50%',
            transform: 'translate(-50%, -50%)',
            backgroundColor: 'rgba(255, 255, 255, 0.95)',
            borderRadius: '12px',
            padding: '20px',
            boxShadow: '0 4px 20px rgba(0, 0, 0, 0.3)',
            maxWidth: '280px',
            textAlign: 'center',
            zIndex: 1000,
            backdropFilter: 'blur(10px)'
          }}
        >
          <h3 style={{ margin: '0 0 12px 0', color: '#333', fontSize: '18px' }}>
            关于 Pets
          </h3>
          <p style={{ margin: '0 0 8px 0', color: '#666', fontSize: '14px', lineHeight: '1.6' }}>
            一个可爱的桌面宠物应用
          </p>
          <p style={{ margin: '0 0 16px 0', color: '#888', fontSize: '12px' }}>
            版本: 1.0.0
          </p>
          <button
            onClick={() => setShowAbout(false)}
            style={{
              backgroundColor: '#4CAF50',
              color: 'white',
              border: 'none',
              padding: '8px 24px',
              borderRadius: '6px',
              cursor: 'pointer',
              fontSize: '14px',
              transition: 'background-color 0.2s'
            }}
            onMouseEnter={(e) => e.target.style.backgroundColor = '#45a049'}
            onMouseLeave={(e) => e.target.style.backgroundColor = '#4CAF50'}
          >
            关闭
          </button>
        </div>
      )}
    </div>
  );
}