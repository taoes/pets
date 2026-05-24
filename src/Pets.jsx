import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  PetWidget,
  codexPetAtlas,
  usePetController
} from "codex-pets-react";

export function Pets() {
  const SCALE = 0.5; // 宠物缩放比例
  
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

  return (
    <div style={{ cursor: 'default' }}>
      <PetWidget
        src="/pets/tater/spritesheet.webp"
        atlas={codexPetAtlas}
        animation={pet.animation}
        position={pet.position}
        pin={pet.pin}
        scale={SCALE}
        draggable={false}
        onAction={petDispatch}
      />
    </div>
  );
}