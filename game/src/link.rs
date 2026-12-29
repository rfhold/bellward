//! Characters that authors lead from outside: scripts, saved worlds and the MCP server.

/// A closed terminal must not end a world, as `eprintln` would.
macro_rules! complain {
    ($($t:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), $($t)*);
    }};
}
use complain;
mod chapters;
pub mod facts;
pub mod folk;
pub mod give;
mod goods;
mod lore;
pub mod moment;
pub mod places;
pub mod race;
pub mod recipes;
pub mod rename;
pub mod script;
pub mod sheet;
pub mod shelves;
pub mod spar;
pub mod told;
pub mod world;
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
pub use world::World;

/// Everything about a text that does not compile, in one line or two.
fn problem(p: &bellward_mind::Problem) -> String {
    let part = |t: &Option<String>| t.as_ref().map_or(String::new(), |t| format!("\n{t}"));
    format!("{}{}{}", p.message, part(&p.code), part(&p.help))
}

/// Sets `over` when the user or the system wants an end.
pub fn listen(over: Arc<AtomicBool>) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?;
    std::thread::Builder::new()
        .name("signals".into())
        .spawn(move || {
            runtime.block_on(async {
                use tokio::signal::{ctrl_c, unix};
                let Ok(mut term) = unix::signal(unix::SignalKind::terminate()) else {
                    return;
                };
                let mut term = std::pin::pin!(term.recv());
                let mut key = std::pin::pin!(ctrl_c());
                // Whichever comes first.
                std::future::poll_fn(|c| {
                    let ready = term.as_mut().poll(c).is_ready() | key.as_mut().poll(c).is_ready();
                    if ready {
                        std::task::Poll::Ready(())
                    } else {
                        std::task::Poll::Pending
                    }
                })
                .await;
            });
            over.store(true, Ordering::Relaxed);
        })?;
    Ok(())
}
