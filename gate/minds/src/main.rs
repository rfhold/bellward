use bellward_gate::Token;
use bellward_minds::*;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

const HELP: &str = "\
bellward-minds [--folder FOLDER] [--opencode PROGRAM] COMMAND

  add NAME --ideal TEXT --token-file FILE [--task TEXT] [--model PROVIDER/MODEL]
      [--url URL]
      Sets up a character's sessions and the watch that wakes it, and starts
      its first round.
      Again for the same NAME: repairs what is missing and changes what is given.
      The task is what is asked of it, up to 600 letters. It may refuse.
  tell NAME...|all --text TEXT
      Says the same to each and starts one round for each. Paused ones are left
      alone.
  list
      What each one does, its wakes and cost today, and what is wrong.
  pause [NAME]
  resume [NAME]
      One, or all.
  remove NAME [--yes]
      Takes away watch, sessions and folder.
  check [--limit DOLLARS] [--compact-over TOKENS]
      Counts the day's cost, stops all at the limit, starts them again on the
      next day, compacts long sessions, finishes an add that found the world
      closed. The numbers are kept.
  timer on|off
      Lets OpenCode run check every ten minutes, without a model.";

fn main() -> ExitCode {
    match run() {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("{text}");
            ExitCode::FAILURE
        }
    }
}

/// Words, and `--name value` pairs taken out of them.
struct Args(Vec<String>);

impl Args {
    fn value(&mut self, name: &str) -> Done<Option<String>> {
        let Some(at) = self.0.iter().position(|a| a == name) else {
            return Ok(None);
        };
        self.0.remove(at);
        if at == self.0.len() {
            return Err(format!("{name} needs a value."));
        }
        Ok(Some(self.0.remove(at)))
    }
    fn flag(&mut self, name: &str) -> bool {
        let at = self.0.iter().position(|a| a == name);
        at.map(|at| self.0.remove(at)).is_some()
    }
    fn end(&self, most: usize) -> Done<()> {
        match self
            .0
            .iter()
            .skip(1)
            .find(|a| a.starts_with("--"))
            .or(self.0.get(most))
        {
            Some(extra) => Err(format!(
                "{extra} is not known here. Try: bellward-minds help"
            )),
            None => Ok(()),
        }
    }
    fn at(&self, n: usize) -> Option<&str> {
        self.0.get(n).map(String::as_str)
    }
}

fn run() -> Done {
    let words: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect();
    let mut args = Args(words.map_err(|_| "The arguments must be UTF-8.")?);
    if args.0.is_empty() || matches!(args.at(0), Some("help" | "--help" | "-h")) {
        return Ok(HELP.into());
    }
    let folder = match args.value("--folder")? {
        Some(f) => std::path::absolute(f).map_err(|e| e.to_string())?,
        None => usual_folder()?,
    };
    let program = match args.value("--opencode")? {
        Some(p) => std::path::absolute(p).map_err(|e| e.to_string())?,
        None => find("opencode").ok_or("opencode is not in PATH. Name it with --opencode.")?,
    };
    let api = OpenCode {
        program: program.clone(),
        patience: Duration::from_secs(180),
    };
    let minds = Minds {
        api: &api,
        store: Store {
            folder: folder.clone(),
        },
        today: chrono::Local::now().format("%Y-%m-%d").to_string(),
        step: Duration::from_secs(1),
    };
    let command = args.at(0).unwrap_or_default().to_string();
    let patience = Duration::from_secs(if command == "check" { 2 } else { 300 });
    let lock = || match minds.store.lock(patience)? {
        Some(lock) => Ok(lock),
        None => Err("Another bellward-minds is still at work.".to_string()),
    };

    match command.as_str() {
        "add" => {
            let wish = Wish {
                ideal: args.value("--ideal")?,
                task: args.value("--task")?,
                token: args
                    .value("--token-file")?
                    .map(|f| read_token(Path::new(&f)))
                    .transpose()?,
                model: args.value("--model")?,
                url: args.value("--url")?,
            };
            args.end(2)?;
            let name = args.at(1).ok_or("Whom? add NAME ...")?;
            let _lock = lock()?;
            minds.add(name, wish)
        }
        "tell" => {
            let text = args.value("--text")?.ok_or("What? tell NAME --text TEXT")?;
            args.end(usize::MAX)?;
            let _lock = lock()?;
            minds.tell(&args.0[1..], &text)
        }
        "list" => {
            args.end(1)?;
            let _lock = lock()?;
            minds.list()
        }
        "pause" | "resume" => {
            args.end(2)?;
            let _lock = lock()?;
            match command.as_str() {
                "pause" => minds.pause(args.at(1)),
                _ => minds.resume(args.at(1)),
            }
        }
        "remove" => {
            let yes = args.flag("--yes");
            args.end(2)?;
            let name = args.at(1).ok_or("Whom? remove NAME")?;
            println!("{}", minds.goes(name)?);
            if !yes && !agreed()? {
                return Ok("Nothing was done.".into());
            }
            let _lock = lock()?;
            minds.remove(name)
        }
        "check" => {
            let limit = number(args.value("--limit")?, |n: &f64| n.is_finite() && *n >= 0.0)?;
            let over = number(args.value("--compact-over")?, |n: &u64| *n >= 1000)?;
            args.end(1)?;
            match minds.store.lock(patience)? {
                Some(_lock) => minds.check(limit, over),
                None if limit.or(over.map(|n| n as f64)).is_some() => {
                    Err("Another bellward-minds is at work, the numbers were not kept.".into())
                }
                None => Ok("Another bellward-minds is at work, nothing to do.".into()),
            }
        }
        "timer" => {
            args.end(2)?;
            let _lock = lock()?;
            match args.at(1) {
                Some("on") => {
                    let me = std::env::current_exe().map_err(|e| e.to_string())?;
                    minds.timer_on(&format!(
                        "{} --folder {} --opencode {} check",
                        quote(&me)?,
                        quote(&folder)?,
                        quote(&program)?
                    ))
                }
                Some("off") => minds.timer_off(),
                _ => Err("timer on, or timer off?".into()),
            }
        }
        other => Err(format!("{other} is not known. Try: bellward-minds help")),
    }
}

fn number<T: std::str::FromStr>(text: Option<String>, fits: fn(&T) -> bool) -> Done<Option<T>> {
    text.map(|t| {
        t.parse()
            .ok()
            .filter(fits)
            .ok_or_else(|| format!("{t} is not a number that fits."))
    })
    .transpose()
}

fn read_token(path: &Path) -> Done<Token> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Token::read(&text).ok_or_else(|| format!("There is no token in {}.", path.display()))
}

fn agreed() -> Done<bool> {
    print!("Type yes to go on: ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    Ok(line.trim() == "yes")
}

fn find(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(name))
        .find(|p| p.is_file())
}

/// For the shell of the timer; plain paths stay as they are.
fn quote(path: &Path) -> Done {
    let text = path.to_str().ok_or("The path is not UTF-8.")?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"/._-+".contains(&b);
    if text.bytes().all(plain) {
        return Ok(text.into());
    }
    if text.contains('\'') {
        return Err("A path with ' in it cannot be used for the timer.".into());
    }
    Ok(format!("'{text}'"))
}
