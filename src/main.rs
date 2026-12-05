use std::io::{self, Write};
use std::process::Command;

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
    println!("Terminategy\n");
    println!("@ Play");
    println!("  Exit\n");

    print!("(w or s) > ");
    io::stdout()
      .flush()
      .unwrap();
    io::stdin()
      .read_line(&mut cmd)
      .expect("Failed to read line.");

    match cmd.trim().to_ascii_lowercase().as_str() {
      "w" => {if num == 1 {num = 0}}
      "s" => {if num == 0 {num = 1}}
      _ => {}
    }
    cmd.clear();
  }
}
