// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::thread; 
use rdev::{listen, Event, EventType}; 
use tauri::{AppHandle, Emitter};
use std::io::BufReader;
use std::io::Cursor;
use rodio::{Decoder, OutputStream, Sink, Source};
use std::time::{Instant, Duration};


#[derive(Debug, Serialize, Deserialize, Clone)]
enum EffectType {
    Fireworks,
    Ripple,    
    Particles, 
}
#[derive(Debug, Serialize, Deserialize, Clone)]
struct AppConfig {
    is_active: bool,       
    effect_type: EffectType, 
    volume: u32,            
    enable_sound: bool,    
}

#[derive(Clone, Serialize)]
struct Payload {
    key: String,
    x: f64,
    y: f64,
}



impl Default for AppConfig {
    fn default() -> Self {
        Self {
            is_active: true,
            effect_type: EffectType::Fireworks,
            volume: 50,
            enable_sound: true,
        }
    }
}




// 4. 設定を保存する関数
fn save_config(config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    // 1. JSON文字列に変換 (serde_json)
    let j = serde_json::to_string(config)?;
    // 2. ファイルを開く/作成 (std::fs::File)
    let path = Path::new("settings.json");
    let mut file = File::create(&path)?;
    // 3. 書き込む (std::io::Write)
    file.write_all(j.as_bytes())?;
    Ok(())
}


const SOUND_DATA: &[u8] = include_bytes!(r"Percussive_Accent11-2(Timbre1).mp3");

fn main() {
    
   
    let config = AppConfig::default();
    println!("初期設定: {:?}", config);



   

    tauri::Builder::default()
        .setup(|app| {
            // ハンドル（操作権）を複製
            
            let app_handle = app.handle().clone();



            // スレッド生成
            // move キーワードで app_handle の所有権をスレッド内に移動させる
            thread::spawn(move || {
                
                let (_stream, stream_handle) = OutputStream::try_default().unwrap();  
                // rdevのリスナーを開始

                let mut last_played = Instant::now();
                let cool_down = Duration::from_millis(300);
                //効果音のクールダウン


                
                let mut x_pos: f64 = 0.0;
                let mut y_pos: f64 = 0.0;
                //マウス座標

                listen(move |event| {
                    match event.event_type {
                        EventType::MouseMove{x, y} => {
                            x_pos = x;
                            y_pos = y;   
                        }



                        EventType::KeyPress(key) => {
                            println!("Rust検知: キーが押されました: {:?}", key);




                            let payload = Payload {
                                key: format!("{:?}", key),
                                x: x_pos,
                                y: y_pos,
                            };



                            if last_played.elapsed() >= cool_down {
                               let cursor = Cursor::new(SOUND_DATA);
                               // Decoder::new は失敗する可能性があるから unwrap よりは丁寧にするのが Rust流
                               
                               if let Ok(source) = Decoder::new(cursor) {
                                  // play_raw は所有権を奪わないから、そのまま再生を投げられる
                                  let _ = stream_handle.play_raw(source.convert_samples());
                               }
                               last_played = Instant::now();
                      
                      }



                            //emit

                            app_handle.emit("keydown-event", payload).unwrap();


                        }
                        _ => {}
                    }
                }).unwrap();
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}