import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import "./App.css";
import confetti from "canvas-confetti";
import { getCurrentWindow } from "@tauri-apps/api/window";



interface Payload {
  key: string;
  x: number;
  y: number;
}

function App() {
  useEffect(() => {
    // 非同期のリスナー設定を管理する
    let unlisten: (() => void) | undefined;

    getCurrentWindow().setIgnoreCursorEvents(true);

    async function setupListener() {
      // ライフサイクルを僕が管理する。勝手に外に行かせない。
      unlisten = await listen<Payload>("keydown-event", (event) => {
        const { x, y } = event.payload;

        const screenWidth = window.innerWidth;
        const screenHeight = window.innerHeight;

        const normalizedX = x / screenWidth;
        const normalizedY = y / screenHeight;

        confetti({
          particleCount: 7,          // 100から激減させる（これが軽さの秘訣）
          angle: 90,                 // 真上や放射状に
          spread: 30,                // 広がりすぎない
          startVelocity: 20,         // 初速（パッと出る）
          gravity: 0.8,              // 重力
          ticks: 30,                 // すぐ消える（計算量を減らす）
          origin: { x: normalizedX, y: normalizedY },
          colors: ['#FFE400', '#FFBD00', '#E89400', '#FFCA6C', '#FDFFB8'], // 金・橙・白系
          shapes: ['circle'],        // 丸い粒にする
          zIndex: 9999,
          disableForReducedMotion: true, // OS設定でアニメOFFの人への配慮
        });
      });
    }

    setupListener();

    // クリーンアップ。これを忘れるのは、メモリに対する背信行為。
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  return (
    <main className="container">
      
    </main>
  );
}

export default App;