use super::{Result, Vote};
use crate::{game::*, gear::*, sound::CUES, valley::Valley};
use bevy::prelude::Vec2;
use serde::{Deserialize, Serialize};
use std::mem::take;

pub type Reply = (Order, Option<String>);

#[derive(Serialize, Deserialize)]
pub struct World {
    player: KeeperId,
    pub paused: bool,
    pub vote: Vote,
    pub reply: Option<Reply>,
    pub round: u32,
    seed: u64,
    trees: usize,
    fire: Vec<(usize, f32)>,
    chests: Vec<bool>,
    pots: Vec<bool>,
    audio: Vec<(u8, f32)>,
}

impl World {
    pub fn capture(
        g: &mut Game,
        player: KeeperId,
        paused: bool,
        vote: Vote,
        reply: Option<Reply>,
        round: u32,
    ) -> Self {
        let v = &g.valley;
        Self {
            player,
            paused,
            vote,
            reply,
            round,
            seed: v.seed,
            trees: v.trees.len(),
            fire: v
                .trees
                .iter()
                .enumerate()
                .filter(|(_, t)| t.fire != 0.)
                .map(|(i, t)| (i, t.fire))
                .collect(),
            chests: v.chests.iter().map(|c| c.full).collect(),
            pots: v.pots.iter().map(|c| c.full).collect(),
            audio: g.remote_sounds[player - 1]
                .drain(..)
                .take(64)
                .filter_map(|(name, weight)| {
                    CUES.iter()
                        .position(|&s| s == name)
                        .map(|i| (i as u8, weight))
                })
                .collect(),
        }
    }

    // The receiver keeps its static valley, collision grid and cached routes.
    pub fn apply(&self, old: &mut Game, mut frame: Game, first: bool) -> Result<()> {
        if !valid_frame(&frame)
            || self.player == 0
            || self.player > frame.partners.len()
            || (!first && (self.player != old.player || frame.partners.len() < old.partners.len()))
            || self.audio.len() > 64
            || self
                .reply
                .as_ref()
                .is_some_and(|(_, s)| s.as_ref().is_some_and(|s| s.len() > 128))
        {
            return Err("Invalid LAN state");
        }
        let changed = old.valley.seed != self.seed;
        if changed && !first {
            return Err("Host changed valley");
        }
        let fresh = changed.then(|| Valley::new(self.seed));
        let v = fresh.as_ref().unwrap_or(&old.valley);
        if self.seed != v.seed
            || v.plots.len() != frame.fort.houses.len()
            || v.props.len() != frame.fort.broken.len()
            || v.chests.len() != frame.fort.smashed.len()
            || !frame.fort.cuts.windows(2).all(|a| a[0] < a[1])
            || frame.fort.cuts.iter().any(|&i| {
                !v.cells
                    .get(i as usize)
                    .is_some_and(|c| c.cliff || v.cuts.binary_search(&i).is_ok())
            })
            || v.trees.len() != self.trees
            || self.chests.len() != v.chests.len()
            || self.pots.len() != v.pots.len()
            || self.fire.len() > v.trees.len()
            || self
                .fire
                .iter()
                .any(|&(i, t)| i >= v.trees.len() || !(-1. ..=6.).contains(&t))
        {
            return Err("Different valleys · use matching game builds");
        }
        let mut valley = fresh.unwrap_or_else(|| take(&mut old.valley));
        for t in &mut valley.trees {
            t.fire = 0.;
        }
        for &(i, t) in &self.fire {
            valley.trees[i].fire = t;
        }
        for (c, &full) in valley.chests.iter_mut().zip(&self.chests) {
            c.full = full;
        }
        for (c, &full) in valley.pots.iter_mut().zip(&self.pots) {
            c.full = full;
        }
        let f = &frame.fort;
        let rebuild = valley.sync_damage(&f.houses, f.walls, f.bridges_down, &f.cuts);
        valley.sculpt_impacts(&frame.fort.scars);
        frame.routes = if changed || rebuild {
            std::array::from_fn(|i| valley.approach(i))
        } else {
            take(&mut old.routes)
        };
        frame.valley = valley;
        frame.sounds = take(&mut old.sounds);
        for &(i, weight) in &self.audio {
            if i >= 2
                && let Some(&name) = CUES.get(i as usize)
                && (0. ..=1.).contains(&weight)
            {
                frame.sounds.push((name, weight));
            }
        }
        frame.swap_view_to(self.player);
        *old = frame;
        Ok(())
    }
}

fn point(p: Vec2) -> bool {
    p.is_finite() && p.abs().max_element() <= 512.
}

fn finite(values: &[f32]) -> bool {
    values.iter().all(|n| n.abs() <= 1.0e9)
}

fn keeper(h: &Hero, k: &Kit) -> bool {
    point(h.p)
        && point(h.walk)
        && point(h.velocity)
        && point(h.brake_dir)
        && h.beam_end.is_finite()
        && h.beam_end.abs().max_element() <= 512.
        && point(h.face)
        && point(h.dash_dir)
        && point(h.charge_end)
        && (0. ..=1.).contains(&h.charge)
        && point(h.landing)
        && finite(&[
            h.hp,
            h.visible_hp(),
            h.mana,
            h.stamina,
            h.stride,
            h.brake,
            h.arc_base,
            h.touchdown,
            h.slam,
            h.fire_cd,
            h.beam,
            h.beam_heat,
            h.beam_cd,
            h.swing,
            h.casting,
            h.charge,
            h.dash,
            h.vault,
            h.work,
            h.revive,
            h.brace,
            h.hurt,
            h.invulnerable,
            h.dash_cd,
            h.weapon_cd,
            h.parry_cd,
            h.vault_cd,
            h.riposte,
            h.perfect,
            h.taunt,
            h.combo_left,
        ])
        && finite(&h.spells)
        && finite(&h.belt)
        && k.salvage <= 10_000_000
        && k.ranks.iter().all(|&r| r <= 3)
        && k.pieces.len() <= 24
        && k.weapon.slot() == Some(Slot::Weapon)
        && k.armour.slot() == Some(Slot::Suit)
        && k.shield.is_none_or(|i| i.slot() == Some(Slot::Guard))
        && k.pieces.iter().all(|p| p.item.slot().is_some())
}

fn valid_frame(g: &Game) -> bool {
    let count = g.partners.len();
    let site = |s: Site| match s {
        Site::House(i) => i < g.fort.houses.len(),
        Site::Wall(i) => i < 4,
        Site::Keep => true,
    };
    g.player == 0
        && (1..MAX_PLAYERS).contains(&count)
        && g.partners.iter().enumerate().all(|(i, a)| {
            a.id == i + 1 && a.notice.len() <= 512 && finite(&[a.notice_left, a.rewind])
        })
        && g.keepers().all(|(id, h, kit)| {
            keeper(h, kit)
                && h.helping.is_none_or(site)
                && h.reviving
                    .is_none_or(|target| target != id && target <= count)
        })
        && (1..=1_000_000).contains(&g.wave)
        && g.cleared <= g.wave
        && g.incoming <= g.roster.len()
        && finite(&[
            g.time,
            g.elapsed,
            g.gate,
            g.shake,
            g.gate_flash,
            g.notice_left,
            g.rewind,
        ])
        && g.shake.abs() < 10.
        && g.roster.len() <= 256
        && g.roster.iter().all(|a| a.road < 4 && a.at.is_finite())
        && g.lanes.len() <= 4
        && g.lanes.iter().all(|&r| r < 4)
        && finite(&g.fort.walls)
        && finite(&g.fort.flash)
        && finite(&g.fort.houses)
        && g.fort
            .alarm
            .is_none_or(|(p, t)| point(p) && (0. ..=2.6).contains(&t))
        && g.fort.scars.len() <= 96
        && g.fort
            .scars
            .iter()
            .all(|&(p, r)| point(p) && (0.01..=16.).contains(&r))
        && g.fallen.len() <= 24
        && g.fallen.iter().all(|b| {
            point(b.p)
                && point(b.face)
                && b.impulse.length() <= 16.
                && (-0.11..=7.).contains(&b.age)
                && (0. ..=65.).contains(&b.height)
                && (0.5..=2.).contains(&b.scale)
        })
        && g.enemies.len() <= 384
        && g.enemies.iter().all(|e| {
            e.road < 4
                && point(e.p)
                && point(e.face)
                && e.impulse.length() <= 16.
                && (0. ..=crate::siege::Enemy::THROW_TIME).contains(&e.throw)
                && point(e.jump_from)
                && finite(&[
                    e.hp, e.max_hp, e.stride, e.stun, e.slow, e.root, e.swing, e.flash, e.cooldown,
                ])
                && (0. ..=64.).contains(&e.climb)
                && (0. ..=1.).contains(&e.leap)
                && e.max_hp > 0.
                && e.windup.is_none_or(|w| {
                    point(w.target) && w.left.is_finite() && w.site.is_none_or(site)
                })
        })
        && g.tethers.len() <= 64
        && g.tethers.iter().all(|c| {
            c.owner <= count
                && c.tip.abs().max_element() <= 512.
                && c.tip.is_finite()
                && (0. ..=0.32).contains(&c.age)
        })
        && g.shafts.len() <= 48
        && g.shafts.iter().all(|s| {
            s.tip.abs().max_element() <= 512.
                && s.tip.is_finite()
                && s.axis.length() <= 1.01
                && (0. ..=6.).contains(&s.age)
        })
        && g.missiles.len() <= 512
        && g.missiles.iter().all(|m| {
            m.owner <= count
                && point(m.from)
                && point(m.target)
                && (0. ..=1.).contains(&m.stop)
                && (0. ..=m.stop).contains(&m.t)
                && m.y0.abs() <= 128.
                && m.y1.abs() <= 128.
                && (0. ..=16.).contains(&m.rise)
                && (0.01..=60.).contains(&m.duration)
                && match m.shot {
                    Shot::Enemy(_, _, Some(s)) => site(s),
                    Shot::Bomb(power) | Shot::Fireball(power) => power.is_finite(),
                    _ => true,
                }
        })
        && g.fields.len() <= 512
        && g.fields.iter().all(|f| {
            f.owner() <= count
                && point(f.p)
                && (0. ..=64.).contains(&f.radius)
                && f.delay.is_finite()
                && f.left.is_finite()
        })
        && g.loot.len() <= 1024
        && g.loot.iter().all(|d| point(d.p) && d.age.is_finite())
        && g.fx.len() <= 1024
        && g.fx.iter().all(|f| {
            point(f.p)
                && point(f.end)
                && f.height.abs() < 128.
                && (0. ..=64.).contains(&f.radius)
                && f.life > 0.
                && f.life.is_finite()
                && (-0.11..=f.life).contains(&f.age)
        })
        && g.notice.len() <= 512
        && g.last_raider.len() <= 128
}
