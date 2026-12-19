use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{BOOL, FALSE, TRUE};
use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler};

static RUNNING: AtomicBool = AtomicBool::new(true);

unsafe extern "system" fn ctrl_handler(ctrl_type: u32) -> BOOL {
    match ctrl_type {
        CTRL_C_EVENT | CTRL_BREAK_EVENT => {
            RUNNING.store(false, Ordering::SeqCst);
            TRUE
        }
        _ => FALSE,
    }
}

//-----------------------------------------------------------------
mod ascii;
use ascii::animation::Animation;
use ascii::background::*;
use ascii::player_ascii::*;

use std::error::Error;
use std::io::{self, Write};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

fn main() {
    if let Err(e) = run() {
        let _ = disable_raw_mode();
        eprintln!("Erro: {e}");
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let ok = unsafe { SetConsoleCtrlHandler(Some(ctrl_handler), TRUE) };
    if ok == FALSE {
        eprintln!("Falha ao registrar o handler.");
        return Err(Box::new(GameError::WindowHandler));
    }

    enable_raw_mode()?;
    let mut input_buffer: Vec<char> = Vec::new();
    let tick_rate = Duration::from_millis(300);
    let mut last_tick = Instant::now();

    let mut player_sprite = PlayerAscii::new();
    let mut background_sprite = BackgroundAscii::new();
    player_sprite.change_animation(1)?;

    //GameLoop
    let loop_result: Result<(), Box<dyn Error>> = (|| {
        while RUNNING.load(Ordering::SeqCst) {
            while event::poll(Duration::from_millis(0))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match (key.code, key.modifiers) {
                        (KeyCode::Char('c'), KeyModifiers::CONTROL) | (KeyCode::Esc, _) => {
                            RUNNING.store(false, Ordering::SeqCst);
                        }
                        (KeyCode::Char(c), _) => {
                            if !input_buffer.contains(&c) {
                                input_buffer.push(c);
                            }
                        }
                        (KeyCode::Backspace, _) => {
                            //input_buffer.pop();
                        }
                        _ => {}
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                last_tick = Instant::now();

                let (bx, by) = background_sprite.get_size();
                let (mut cur_x, mut cur_y) = player_sprite.get_position_rel();
                let mut player_moved = false;

                for &ch in &input_buffer {
                    match ch {
                        'w' => {
                            cur_y = cur_y.saturating_sub(1);
                            player_moved = true;
                        }
                        's' => {
                            cur_y = cur_y.saturating_add(1);
                            player_moved = true;
                        }
                        'a' => {
                            cur_x = cur_x.saturating_sub(1);
                            player_moved = true;
                        }
                        'd' => {
                            cur_x = cur_x.saturating_add(1);
                            player_moved = true;
                        }
                        _ => {}
                    }
                }
                input_buffer.clear();

                if player_moved {
                    player_sprite.set_position_rel(cur_x, cur_y, bx, by)?;
                    player_sprite.update_frame();
                } else if player_sprite.get_frame_number() != 1 {
                    player_sprite.set_frame_number(1)?;
                }

                let mut scene: Vec<&dyn Animation> = Vec::new();
                scene.push(&mut player_sprite);
                render(&background_sprite, &scene)?;

            }
            thread::sleep(Duration::from_millis(10));
        }
        Ok(())
    })();
    disable_raw_mode()?;
    loop_result?;
    save()?;
    Ok(())
}

#[derive(Debug)]
pub enum GameError {
    WindowHandler,
    Save(Box<dyn Error>),
    AnimationInvalidID,
    AnimationInvalidFrame,
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Game Error! : {}", format!("{:?}", self))
    }
}

impl Error for GameError {}

fn save() -> Result<(), GameError> {
    println!("\nSaving...");
    Ok(())
}

fn render(background: &BackgroundAscii, scene: &Vec<&dyn Animation>) -> Result<(), Box<dyn Error>> {
    clearscreen::clear()?;
    //crossterm::queue!(io::stdout(), crossterm::cursor::MoveTo(0, 0))?;

    let mut real_bc: Vec<&str> = Vec::from(background.get_frame());
    let (background_x, background_y) = background.get_size();

    for element in scene {
        let (x, y) = element.get_position_rel();
        let (size_x, size_y) = element.get_size();
        let sprite = element.get_frame();

        for sy in 0..size_y {
            let target_y = y + sy;
            if target_y >= background_y {
                break;
            }

            for sx in 0..size_x {
                let target_x = x + sx;
                if target_x >= background_x {
                    break;
                }

                let sprite_idx = sy * size_x + sx;
                if let Some(&pixel) = sprite.get(sprite_idx) {
                    if pixel != "%" {
                        let bc_idx = target_y * background_x + target_x;
                        if let Some(cell) = real_bc.get_mut(bc_idx) {
                            *cell = pixel
                        }
                    }
                }
            }
        }
    }

    for row in real_bc.chunks(background_x) {
        for &ch in row {
            print!("{}", ch);
        }
        println!("");
    }

    io::stdout().flush()?;

    Ok(())
}
