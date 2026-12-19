use std::io::{self, Write};
use std::process::Command;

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
    let mut map = String::from(concat!(
        "Use  ## ## Level\n",
        "WASD #   # 1-1\n",
        "to   #   #\n",
        "move #   #\n",
        "     # @ #\n",
        "     #####\n"
    ));
    let mut pos = Vector2 {
        x: 8,
        y: 4,
    };
    let mut cmd = String::new();

    print!("{map}\n> ");
    io::stdout()
        .flush()
        .unwrap();
    io::stdin()
        .read_line(&mut cmd)
        .expect("Failed to read line.");
}

fn endless() {}
