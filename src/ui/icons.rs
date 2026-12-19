use super::*;
use Item::*;

const IRON: Ink = ink(0xb5d0dd);
const FIRE: Ink = ink(0xff9548);
const LEATHER: Ink = ink(0xd18a4e);
const AZURE: Ink = ink(0x6bb4fe);
const AMETHYST: Ink = ink(0xd0a8ff);

struct Icon<'a, 'b> {
    c: &'a Canvas<'b>,
    x: f32,
    y: f32,
    s: f32,
}
impl Icon<'_, '_> {
    fn shape(&self, points: &[(f32, f32)], col: Ink) {
        let path = points
            .iter()
            .map(|&(u, v)| self.c.pos(self.x + u * self.s, self.y + v * self.s))
            .collect();
        self.c
            .p
            .add(egui::Shape::convex_polygon(path, col, Stroke::NONE));
    }
    fn stroke(&self, points: &[(f32, f32)], width: f32, col: Ink) {
        let path = points
            .iter()
            .map(|&(u, v)| self.c.pos(self.x + u * self.s, self.y + v * self.s))
            .collect();
        self.c.p.add(egui::Shape::line(
            path,
            Stroke::new(self.c.scale * self.s * width, col),
        ));
    }
    fn dot(&self, u: f32, v: f32, r: f32, col: Ink) {
        self.c
            .dot(self.x + u * self.s, self.y + v * self.s, r * self.s, col);
    }
    fn diamond(&self, u: f32, v: f32, r: f32, col: Ink) {
        self.c
            .diamond(self.x + u * self.s, self.y + v * self.s, r * self.s, col);
    }
}
impl Canvas<'_> {
    pub(super) fn sorcery(&self, x: f32, y: f32, r: f32, fire: bool) {
        let p = self.icon(x, y, r);
        if fire {
            p.shape(
                &[(-10., -10.), (6., -2.), (9., 3.), (3., 9.), (-2., 6.)],
                ink(0xe7451c),
            );
            p.shape(&[(-10., -4.), (3., 1.), (5., 8.), (-2., 7.)], FIRE);
            p.shape(&[(-3., -10.), (7., 0.), (6., 5.), (2., 6.)], FIRE);
            p.dot(3.1, 3., 6., FIRE);
            p.dot(3.4, 3.6, 4.2, BRASS);
            p.dot(4.5, 4.4, 2.7, PAPER);
            p.diamond(5., -6., 1.2, BRASS);
            p.diamond(-5., 6., 1.3, FIRE);
        } else {
            p.shape(&[(-9., 8.), (4., -7.), (7., -4.), (-6., 9.)], ink(0x338bdd));
            p.stroke(&[(-8., 8.), (5., -5.)], 2.4, MINT);
            p.stroke(&[(-5., 4.), (5., -5.)], 0.9, PAPER);
            p.stroke(&[(-10., 5.), (-3., -3.)], 0.74, AZURE);
            p.stroke(&[(-2., 6.), (2., 1.)], 0.74, AZURE);
            p.diamond(4., -4., 3.6, AZURE);
            p.shape(&[(-3., -4.), (4., -5.7), (10., -4.), (4., -2.4)], PAPER);
            p.shape(&[(4., -10.), (5.7, -4.), (4., 3.), (2.4, -4.)], PAPER);
        }
    }

    pub(super) fn action(&self, x: f32, y: f32, r: f32, action: Action) {
        if !action.second {
            self.skill(x, y, r, action.skill);
            return;
        }
        let p = self.icon(x, y, r);
        match action.skill {
            Skill::Melee => {
                p.shape(
                    &[(-7., -1.5), (5., -1.5), (10., 0.), (5., 1.5), (-7., 1.5)],
                    PAPER,
                );
                p.stroke(&[(-5., -4.), (-5., 4.)], 1.8, BRASS);
                for sign in [-1., 1.] {
                    p.stroke(
                        &[(-9., sign * 6.), (0., sign * 6.), (4., sign * 3.7)],
                        1.3,
                        BRASS,
                    );
                }
            }
            Skill::Alchemy => {
                for (i, dy) in [-5., 0., 5.].into_iter().enumerate() {
                    let dx = if i == 1 { 9. } else { 6. };
                    p.shape(
                        &[(-9., 0.), (dx - 4., dy - 2.), (dx, dy), (dx - 4., dy + 2.)],
                        FIRE,
                    );
                    p.diamond(dx + 1., dy * 1.35, 1.35, BRASS);
                }
                p.dot(-7., 0., 2.4, PAPER);
            }
            Skill::Arcane => {
                for (x, col) in [(-5., AZURE), (4., AMETHYST)] {
                    p.stroke(
                        &[
                            (x + 3., -6.),
                            (x, -9.),
                            (x - 3., -4.),
                            (x - 3., 4.),
                            (x, 9.),
                            (x + 3., 6.),
                        ],
                        1.6,
                        col,
                    );
                }
                p.stroke(&[(-6., 0.), (9., 0.)], 1.65, PAPER);
                p.shape(&[(5., -3.), (10., 0.), (5., 3.)], PAPER);
            }
            Skill::Enchanting => {
                for i in 0..8 {
                    let (a, b) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    p.stroke(&[(3. * a, 3. * b), (9. * a, 9. * b)], 1.55, AZURE);
                }
                p.diamond(0., 0., 5.3, AMETHYST);
                p.diamond(0., 0., 2.7, PAPER);
            }
            Skill::Defence => {
                p.stroke(&[(-6., -9.), (-6., 9.)], 1.8, BRASS);
                p.shape(&[(-5., -7.), (8., -5.), (4., -1.), (-5., -2.)], AZURE);
                p.shape(&[(-5., -2.), (4., -1.), (8., 4.), (-5., 2.)], IRON);
                p.diamond(-1., -2., 2., PAPER);
            }
            Skill::Devotion => {
                for sign in [-1., 1.] {
                    p.shape(
                        &[
                            (sign * 2., 3.),
                            (sign * 10., -4.),
                            (sign * 8., 3.),
                            (sign * 3., 8.),
                        ],
                        BRASS,
                    );
                }
                p.stroke(&[(0., -8.), (0., 2.)], 2.8, MINT);
                p.stroke(&[(-5., -3.), (5., -3.)], 2.8, MINT);
            }
        }
    }
    fn icon(&self, x: f32, y: f32, r: f32) -> Icon<'_, '_> {
        Icon {
            c: self,
            x,
            y,
            s: r / 10.,
        }
    }
    pub(super) fn bell(&self, x: f32, y: f32, r: f32, col: Ink) {
        let p = self.icon(x, y, r);
        p.dot(0., -7.4, 1.95, col);
        p.dot(0., -7.4, 0.89, BLACK);
        p.shape(
            &[
                (-6., 3.),
                (-5., -2.8),
                (-3.3, -5.3),
                (0., -6.5),
                (3.3, -5.3),
                (5., -2.8),
                (6., 3.),
            ],
            col,
        );
        p.shape(&[(-6., 2.9), (6., 2.9), (8., 5.5), (-8., 5.5)], col);
        p.shape(&[(-7.1, 4.1), (7.1, 4.1), (7.5, 4.7), (-7.5, 4.7)], BLACK);
        p.shape(
            &[(1., -5.7), (4., -3.2), (5., 2.7), (3.4, 2.7)],
            fade(BLACK, 72),
        );
        p.dot(0., 7.1, 1.65, col);
    }
    pub(super) fn crest(&self, x: f32, y: f32, r: f32) {
        self.bell(x, y, r * 0.77, BRASS);
        let p = self.icon(x, y, r);
        for d in [-1., 1.] {
            p.stroke(
                &[
                    (d * 3., -8.6),
                    (d * 7., -6.),
                    (d * 8., 2.),
                    (d * 5., 6.),
                    (0., 9.4),
                ],
                0.54,
                BRASS,
            );
            p.shape(&[(d * 10., -2.), (d * 14., -3.), (d * 9.9, -0.65)], BRASS);
            p.shape(&[(d * 10., 0.8), (d * 12.4, 0.7), (d * 9.8, 2.)], BRASS);
        }
        p.diamond(0., -9.5, 1.21, BRASS);
    }
    pub(super) fn towers(&self, x: f32, y: f32, r: f32, col: Ink) {
        let p = self.icon(x, y, r);
        p.shape(&[(-8., -3.), (8., -3.), (8., 7.), (-8., 7.)], col);
        for dx in [-6., 0., 6.] {
            p.stroke(&[(dx, -8.), (dx, -2.)], 4., col);
        }
        p.dot(0., 2.3, 2.4, BLACK);
        p.stroke(&[(0., 2.), (0., 7.)], 4.7, BLACK);
    }
    pub(super) fn scales(&self, x: f32, y: f32, r: f32, col: Ink) {
        let p = self.icon(x, y, r);
        p.stroke(&[(0., -8.), (0., 7.)], 1.8, col);
        p.stroke(&[(-9., -5.), (9., -5.)], 1.8, col);
        p.stroke(&[(-5., 7.), (5., 7.)], 2., col);
        p.dot(0., -6., 2., col);
        for dx in [-6., 6.] {
            p.stroke(&[(dx - 3., 1.), (dx, -5.), (dx + 3., 1.)], 0.95, col);
            p.shape(
                &[(dx - 4., 1.), (dx + 4., 1.), (dx + 2., 4.), (dx - 2., 4.)],
                col,
            );
        }
    }
    pub(super) fn item(&self, x: f32, y: f32, r: f32, i: Item) {
        let p = self.icon(x, y, r);
        match i {
            Powder => {
                p.shape(
                    &[
                        (-6., -5.),
                        (6., -5.),
                        (7., 2.),
                        (6., 8.),
                        (-6., 8.),
                        (-7., 2.),
                    ],
                    LEATHER,
                );
                for y in [-3., 6.] {
                    p.stroke(&[(-7., y), (7., y)], 2., IRON);
                }
                p.stroke(&[(0., -5.), (2., -9.), (6., -8.)], 1.7, BRASS);
                p.diamond(7., -8., 2.8, FIRE);
                p.diamond(0., 1.5, 3.6, FIRE);
            }
            Health | Oil | Storm | Retort | Ether => {
                let color = match i {
                    Health => ink(0xf06662),
                    Oil => FIRE,
                    Storm => AZURE,
                    Ether => ink(0xc297fe),
                    _ => MINT,
                };
                p.stroke(&[(0., -9.), (0., -1.)], 4., BRASS);
                p.stroke(&[(-3., -6.), (3., -6.)], 2., IRON);
                p.shape(
                    &[
                        (-2., -4.),
                        (2., -4.),
                        (7., 1.),
                        (6., 6.),
                        (3., 9.),
                        (-3., 9.),
                        (-6., 6.),
                        (-7., 1.),
                    ],
                    IRON,
                );
                p.shape(
                    &[
                        (-5.8, 1.),
                        (5.8, 1.),
                        (5., 5.4),
                        (2., 8.),
                        (-2., 8.),
                        (-5., 5.4),
                    ],
                    color,
                );
                p.stroke(&[(-4.3, 1.), (-2.6, -1.)], 1.6, PAPER);
                if i == Health {
                    p.stroke(&[(-2.5, 4.), (2.5, 4.)], 1.3, PAPER);
                    p.stroke(&[(0., 1.5), (0., 6.5)], 1.3, PAPER);
                }
                if i == Storm {
                    p.diamond(0., 4., 2., PAPER);
                }
            }
            Repair => self.towers(x, y, r, IRON),
            Salvage => {
                p.shape(
                    &[(-9., 4.), (-4., -3.), (3., -2.), (7., 5.), (0., 8.)],
                    IRON,
                );
                p.shape(
                    &[(-3., -5.), (4., -9.), (9., -5.), (7., 1.), (4., -3.)],
                    LEATHER,
                );
                p.shape(&[(-9., 4.), (7., 5.), (0., 8.)], ink(0x7c99b5));
            }
            Coat | Jack | Mail | Steel => {
                let col = match i {
                    Coat => ink(0xba936f),
                    Jack => LEATHER,
                    Mail => ink(0x80a8c7),
                    _ => IRON,
                };
                p.shape(&[(-7., -7.), (7., -7.), (5., 8.), (-5., 8.)], col);
                for d in [-1., 1.] {
                    p.shape(
                        &[(4. * d, -8.), (8. * d, -7.), (10. * d, -2.), (5. * d, 0.)],
                        col,
                    );
                }
                p.shape(&[(-3., -7.), (3., -7.), (0., -3.)], BLACK);
                p.shape(
                    &[(0., -3.), (5.7, -5.), (5., 8.), (0., 8.)],
                    fade(BLACK, 68),
                );
                p.stroke(&[(-5., 4.), (5., 4.)], 1.6, BLACK);
                p.diamond(0., 4., 1.6, BRASS);
                if i == Steel {
                    p.stroke(&[(-5., -2.), (0., 1.), (5., -2.)], 1.1, PAPER);
                }
                if i == Mail {
                    for v in [-2., 0., 2.] {
                        p.stroke(&[(-4., v), (4., v)], 0.65, IRON);
                    }
                }
            }
            Shield | Pilgrim => {
                p.shape(
                    &[
                        (-8., -6.),
                        (0., -9.),
                        (8., -6.),
                        (6., 4.),
                        (0., 10.),
                        (-6., 4.),
                    ],
                    BRASS,
                );
                p.shape(
                    &[
                        (-6.4, -5.),
                        (0., -7.3),
                        (6.4, -5.),
                        (4.5, 3.),
                        (0., 7.6),
                        (-4.5, 3.),
                    ],
                    ink(0x345883),
                );
                if i == Pilgrim {
                    self.bell(x, y, r * 0.66, BRASS);
                } else {
                    p.diamond(0., -0.6, 4., IRON);
                }
            }
            Sword | Greatsword => {
                p.stroke(&[(-8., 8.), (0., 0.)], 2.2, LEATHER);
                p.shape(
                    &[(-5., 2.), (5., -8.), (9., -9.), (8., -5.), (-2., 5.)],
                    IRON,
                );
                p.shape(&[(-5., 2.), (5., -8.), (9., -9.), (-3., 3.)], PAPER);
                p.stroke(&[(-7., -1.), (1., 7.)], 2., BRASS);
                p.diamond(-8., 8., 1.6, BRASS);
                if i == Greatsword {
                    p.stroke(&[(-3.5, -3.), (3.5, 3.)], 1.7, BRASS);
                }
            }
            Cinderheart | Hammer => {
                let color = if i == Hammer { MINT } else { FIRE };
                p.stroke(&[(-8., 8.), (3., -3.)], 2.8, LEATHER);
                p.shape(
                    &[(-5., -6.), (0., -10.), (10., 0.), (6., 5.)],
                    ink(0x8897ae),
                );
                p.stroke(&[(-3., -7.), (7., 3.)], 2.8, color);
                p.diamond(2., -2., 2.7, BRASS);
            }
            Moonspool => {
                p.stroke(
                    &[(-9., -7.), (1., -7.), (6., -3.), (8., 3.), (7., 9.)],
                    2.5,
                    AMETHYST,
                );
                p.stroke(&[(-9., -7.), (7., 9.)], 0.9, PAPER);
                p.stroke(&[(-6., 7.), (7., -6.)], 1.35, BRASS);
                p.diamond(7., -6., 2.3, PAPER);
            }
            Tidefork => {
                p.stroke(&[(-8., 8.), (2., -2.)], 2.2, BRASS);
                p.stroke(
                    &[(6., -10.), (-0.5, -3.5), (3.5, 0.5), (8., -4.)],
                    2.2,
                    MINT,
                );
            }
            Wand => {
                p.stroke(&[(-7., 8.), (4., -4.)], 2.3, BRASS);
                p.diamond(4., -4., 5.2, AMETHYST);
                p.diamond(3., -5., 2., PAPER);
            }
            Censer => {
                p.stroke(&[(-6., 1.), (0., -9.), (6., 1.)], 1.2, BRASS);
                p.shape(
                    &[(-7., 1.), (7., 1.), (4., 6.), (0., 9.), (-4., 6.)],
                    LEATHER,
                );
                p.stroke(&[(-7., 1.), (7., 1.)], 2., BRASS);
                p.diamond(0., 4., 2., PAPER);
            }
            Silk | Ember => {
                let color = if i == Silk { MINT } else { FIRE };
                p.diamond(0., 0., 9., color);
                p.diamond(0., 0., 6., BLACK);
                p.stroke(&[(0., -6.), (-2., 0.), (3., -1.), (0., 6.)], 1.55, color);
            }
        }
    }
    pub(super) fn skill(&self, x: f32, y: f32, r: f32, skill: Skill) {
        let p = self.icon(x, y, r);
        match skill {
            Skill::Melee => {
                self.item(x, y, r, Greatsword);
                p.stroke(&[(-9., -2.), (-8., -6.), (-4., -8.), (1., -9.)], 1.5, ROSE);
            }
            Skill::Alchemy => self.item(x, y, r, Retort),
            Skill::Defence => self.item(x, y, r, Shield),
            Skill::Enchanting => {
                p.diamond(0., 0., 9.5, AMETHYST);
                p.diamond(0., 0., 7., BLACK);
                p.diamond(0., 0., 3.6, PAPER);
                p.dot(-8., -6., 1., AMETHYST);
                p.dot(8., 6., 1., AMETHYST);
            }
            Skill::Arcane => {
                p.shape(&[(-7., 1.), (2., -10.), (7., -10.), (-1., 1.)], MINT);
                p.shape(&[(-7., 1.), (6., -2.), (-5., 10.), (-1., 1.)], AZURE);
                p.stroke(&[(-5., 1.), (4., -1.), (-4., 8.)], 1.1, PAPER);
            }
            Skill::Devotion => self.bell(x, y, r, BRASS),
        }
    }
}
