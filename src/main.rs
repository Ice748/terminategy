use std::io::{self, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;

struct Vector2 {
    x: i8,
    y: i8,
}

fn clear() {
    if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "cls"])
            .status()
            .unwrap();
    } else {
        Command::new("clear")
            .status()
            .unwrap();
    }
}

fn get_char_by_pos(map: &[String], pos: Vector2) -> char {
    map[pos.y as usize].chars().nth(pos.x as usize).unwrap()
}

fn main() {
    let mut cmd = String::new();
    let mut num: i8 = 0;
    loop {
        clear();
        println!("Terminategy");
        println!("{} Play", if num == 0 {"@"} else {" "});
        println!("{} Exit\n", if num == 1 {"@"} else {" "});

        print!("> ");
        io::stdout()
            .flush()
            .unwrap();
        io::stdin()
            .read_line(&mut cmd)
            .expect("Failed to read line.");

        match cmd.trim().to_ascii_lowercase().as_str() {
            "w" => {if num == 1 {num = 0}}
            "s" => {if num == 0 {num = 1}}
            "e" => {if num == 0 {mode_select()} else {break}}
            _ => {}
        }
        cmd.clear();
    }
    clear();
}

fn mode_select() {
    let mut cmd = String::new();
    let mut num: i8 = 0;
    loop {
        clear();
        println!("Select game mode:");
        println!(" {} Story", if num == 0 {"@"} else {" "});
        println!(" Endless {}\n", if num == 1 {"@"} else {" "});

        print!("> ");
        io::stdout()
            .flush()
            .unwrap();
        io::stdin()
            .read_line(&mut cmd)
            .expect("Failed to read line.");

        match cmd.trim().to_ascii_lowercase().as_str() {
            "w" => {if num == 1 {num = 0}}
            "s" => {if num == 0 {num = 1}}
            "e" => {if num == 0 {story()} else {endless()}}
            _ => {}
        }
        cmd.clear();
    }
}

fn story() {
    let mut map: Vec<String> = vec![
        String::from("Use  ## ## Level\n"),
        String::from("WASD #   # 1-1\n"),
        String::from("to   #   #\n"),
        String::from("move #   #\n"),
        String::from("     # @ #\n"),
        String::from("     #####\n"),
    ];
    let mut pos = Vector2 {
        x: 7,
        y: 4,
    };
    let mut cmd = String::new();

    print!("{}\n> ", map.join(""));
    io::stdout()
        .flush()
        .unwrap();
    io::stdin()
        .read_line(&mut cmd)
        .expect("Failed to read line.");

    for c in cmd.trim().chars() {
        
        match c.to_ascii_lowercase() {
            'w' => {if get_char_by_pos(&map, pos.y + 1) != '#' {pos.y -= 1}}
            'a' => {if get_char_by_pos(&map, pos.x - 1) != '#' {pos.x -= 1}}
            's' => {if get_char_by_pos(&map, pos.y - 1) != '#' {pos.y += 1}}
            'd' => {if get_char_by_pos(&map, pos.x + 1) != '#' {pos.x += 1}}
            _ => {}
        }
        thread::sleep(Duration::from_secs_f32(0.25));
    }
}

fn endless() {}
