use super::*;
use crate::lan::{PORT, Status};

fn digits(c: &Canvas, value: &mut String, ip: bool) {
    let limit = if ip { 15 } else { 6 };
    if c.hit(Backspace) {
        value.pop();
    }
    if c.hit(Delete) {
        value.clear();
    }
    if c.active {
        for key in c.keys.get_just_pressed() {
            let ch = match key {
                Digit0 | Numpad0 => '0',
                Digit1 | Numpad1 => '1',
                Digit2 | Numpad2 => '2',
                Digit3 | Numpad3 => '3',
                Digit4 | Numpad4 => '4',
                Digit5 | Numpad5 => '5',
                Digit6 | Numpad6 => '6',
                Digit7 | Numpad7 => '7',
                Digit8 | Numpad8 => '8',
                Digit9 | Numpad9 => '9',
                Period | NumpadDecimal if ip => '.',
                _ => continue,
            };
            if value.len() < limit {
                value.push(ch);
            }
        }
    }
}

fn code(c: &Canvas, x: f32, y: f32, value: &str, active: bool) {
    for i in 0..6 {
        let a = x + i as f32 * 46.;
        c.rect([a, y, 39., 45.], 4., fade(PALE, 22));
        if let Some(ch) = value.chars().nth(i) {
            c.bold(a + 19.5, y + 22., C, 26., PAPER, ch);
        }
        if active && i == value.len().min(5) {
            c.line(a + 4., y + 42., a + 35., y + 42., 2., BRASS);
        }
    }
}

pub(super) fn show(c: &Canvas, s: &mut Session, g: &Game) {
    let (x, y) = c.dialog(586., 592.);
    let n = &mut s.lan;
    c.serif(x, y + 21., L, 31., PAPER, "LAN co-op");
    c.bold(
        x + 518.,
        y + 21.,
        R,
        16.,
        BRASS,
        format!("{}   ·   {}", g.kit.calling.name(), g.kit.patron.name()),
    );
    c.text(
        x,
        y + 69.,
        L,
        17.,
        PALE,
        format!(
            "Up to {} keepers. Full friendly fire. Anyone can pause.",
            crate::game::MAX_PLAYERS
        ),
    );
    c.line(x, y + 97., x + 518., y + 97., 1., fade(GREY, 75));
    let submit = c.hit(Enter) || c.hit(NumpadEnter);
    match n.status {
        Status::Setup => {
            if c.button([x, y + 122., 252., 43.], "Host    ·    H", s.tab == 0) || c.hit(KeyH) {
                s.tab = 0;
                s.index = 0;
                n.message.clear();
            }
            if c.button(
                [x + 266., y + 122., 252., 43.],
                "Join    ·    J",
                s.tab == 1,
            ) || c.hit(KeyJ)
            {
                s.tab = 1;
                s.index = 0;
                n.message.clear();
            }
            if s.tab == 0 {
                let count = n.addresses.len();
                c.bold(x, y + 203., L, 15., BRASS, "HOST ADDRESS");
                if c.button([x + 408., y + 187., 48., 38.], "‹", false) || c.hit(ArrowLeft) {
                    n.selected = (n.selected + count - 1) % count;
                }
                if c.button([x + 470., y + 187., 48., 38.], "›", false) || c.hit(ArrowRight) {
                    n.selected = (n.selected + 1) % count;
                }
                if c.hit(End) {
                    n.selected = count - 1;
                }
                if c.hit(Home) {
                    n.selected = 0;
                }
                let ip = n.addresses[n.selected];
                c.bold(x, y + 242., L, 25., PAPER, ip);
                c.prose(x,y+271.,503.,17.,PALE,if ip.is_loopback(){
                    "This computer only. For another computer, choose the address of your local network."
                }else{
                    "Choose your LAN or Tailscale IPv4 address. Give your teammates the address and invite code."
                });
                if (c.button([x, y + 371., 518., 49.], "Open a watch    ·    Enter", true)
                    || submit)
                    && let Err(e) = n.host()
                {
                    n.message = e.into();
                }
            } else {
                let address = [x, y + 212., 518., 45.];
                if c.clicked(address) {
                    s.index = 0;
                }
                if c.clicked([x, y + 300., 269., 45.]) {
                    s.index = 1;
                }
                if c.hit(Tab) || c.hit(ArrowDown) || c.hit(ArrowUp) {
                    s.index ^= 1;
                }
                let ip = s.index == 0;
                if ip {
                    digits(c, &mut n.address, true);
                } else {
                    digits(c, &mut n.code, false);
                }
                c.bold(x, y + 193., L, 14., BRASS, "HOST IPv4 ADDRESS");
                c.rect(address, 4., fade(PALE, 22));
                c.bold(
                    x + 14.,
                    y + 235.,
                    L,
                    21.,
                    if n.address.is_empty() { GREY } else { PAPER },
                    if n.address.is_empty() {
                        "192.168.1.2"
                    } else {
                        &n.address
                    },
                );
                if ip {
                    c.line(x + 5., y + 254., x + 513., y + 254., 2., BRASS);
                }
                c.bold(x, y + 281., L, 14., BRASS, "INVITE CODE");
                code(c, x, y + 300., &n.code, !ip);
                c.text(
                    x + 518.,
                    y + 322.,
                    R,
                    15.,
                    PALE,
                    "Tab   Next       Del   Clear",
                );
                if c.button([x, y + 371., 518., 49.], "Join watch    ·    Enter", true) || submit {
                    if ip && submit {
                        s.index = 1;
                    } else if let Err(e) = n.join() {
                        n.message = e.into();
                    }
                }
            }
        }
        Status::Listening => {
            c.bold(x, y + 143., L, 21., MINT, "Waiting for a keeper…");
            c.text(x, y + 203., L, 15., BRASS, "HOST IPv4 ADDRESS");
            c.bold(x, y + 242., L, 25., PAPER, n.addresses[n.selected]);
            c.text(x, y + 281., L, 15., BRASS, "INVITE CODE");
            code(c, x, y + 300., &n.code, false);
            c.prose(x,y+376.,518.,17.,PALE,"Guests choose Join and enter these details. Once the first guest joins, wait for the rest before you start wave one.");
        }
        Status::Joining => c.bold(x, y + 240., L, 22., MINT, format!("Joining {}…", n.address)),
        Status::Playing => return,
    }
    if !n.message.is_empty() {
        c.bold(x, y + 449., L, 16., ROSE, &n.message);
    }
    c.text(
        x,
        y + 484.,
        L,
        15.,
        GREY,
        format!("Trusted networks only   ·   Unencrypted   ·   TCP {PORT}"),
    );
    if c.link([x - 11., y + 510., 132., 36.], "Back    ·    Esc") {
        s.close();
    }
}
