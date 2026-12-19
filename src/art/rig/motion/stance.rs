use super::*;

pub(super) fn foot(
    motion: &Motion,
    pose: &mut Pose,
    m: &Beat,
    side: usize,
    j: usize,
    relative: Vec3,
    floor: impl Fn(Vec3) -> f32,
) {
    let rig = pose.rig;
    let s = SIDES[side];
    let stride = motion.stride + if side == LEFT { 0. } else { PI };
    let (contact, swing) = stride.sin_cos();
    let run = motion.run;
    let walk = motion.speed;
    let stand = 1. - walk;
    let human = rig.family.is_none();
    let forward = relative.normalize_or(Vec3::Z);
    let reach = rig.p(j).y;
    let mut goal = rig.p(j + 2);
    let mut push = swing * (0.41 + 0.093 * run);
    let mut lift = 0.;
    let mut pitch = 0.;
    if human {
        // Linear travel under the hips keeps a planted sole still in world space.
        let phase = (stride + PI * 0.5).rem_euclid(TAU) - PI;
        let cadence = 2.14 - 0.83 * run;
        let extension = 0.354 + 0.063 * run;
        let plant = extension * cadence;
        if phase.abs() <= plant {
            push = -phase / cadence;
        } else {
            let recover = if phase < 0. { phase + TAU } else { phase };
            let t = (recover - plant) / (TAU - 2. * plant);
            let curl = (PI * t).sin().max(0.);
            let heel = (TAU * t).sin();
            push = extension * (2. * soft(t) - 1.) - (0.076 + 0.069 * run) * heel;
            lift = (0.195 + 0.179 * run) * curl * curl * (1. + 0.46 * heel);
            pitch = (0.59 + 0.48 * run) * curl * (0.46 + 0.77 * heel);
            lift += pitch.max(0.) * 0.163;
        }
    }
    let push = push * walk * reach;
    goal.z += forward.z * push;
    goal.x += forward.x * push * 0.85;
    // Open the hips for side steps so the recovering foot passes behind the planted one.
    goal.z += s * relative.x * reach * 0.245;
    goal.x += s * relative.x.abs() * reach * 0.094;
    if human {
        goal.z += s * stand * (0.099 + 0.106 * motion.step + 0.07 * motion.blocking);
        goal.x += s * stand * (0.009 + 0.076 * motion.step);
        goal += m.stop_dir * (0.21 * s * motion.brace_leg + 0.09) * m.skid;
        goal.x += s * (0.085 * m.skid + 0.111 * motion.spring);
        goal.z += s * (0.074 * motion.spring + 0.116 * m.plunge);
        goal.z += m.press * (0.14 + (0.165 + 0.078 * m.overhead) * s) * stand;
        if side == LEFT {
            goal.y += stand * m.press * (1. - m.press) * 0.28;
        }
    } else if rig.clavicles[side].is_some() {
        goal.z += s * stand * reach * 0.13;
    }
    let leave = soft((0.49 - contact) * 0.85) * walk;
    let behind = (-swing * forward.z).max(0.);
    let kick = soft((0.7 - contact) * 0.75) * behind * walk;
    let airborne = (-contact).max(0.) * walk;
    let lift = if human {
        lift * walk
    } else {
        0.18 * leave + 0.034 * airborne + run * (0.146 * leave + 0.26 * kick)
    };
    goal.z -= reach
        * (m.hop * (if side == LEFT { -0.52 } else { 0.59 })
            + m.roll * 0.5
            + motion.kneel * f32::from(side == RIGHT) * 0.63);
    goal.y += reach * (lift + 0.52 * m.hop + 0.31 * m.airborne + 0.69 * m.roll);
    if human {
        goal.y += 0.11 * m.rising * s;
        goal = goal.lerp(
            rig.p(j + 2) + vec3(s * 0.058, if side == LEFT { 0.04 } else { 0.32 }, s * 0.31),
            m.drive,
        );
    }
    if m.airborne <= 0. && m.hop <= 0. && m.roll <= 0. {
        goal.y += floor(goal);
    }
    let yaw = motion.legs + s * stand * 0.09;
    let pole = Quat::from_rotation_y(yaw) * vec3(0.15 * s, 0., 1.);
    let heel = spin(vec3(
        if human {
            pitch * walk + 0.34 * m.hop - 0.19 * s * m.hop
                + 0.21 * motion.kneel * f32::from(side == RIGHT)
        } else {
            0.21 * airborne + 0.39 * m.airborne + 0.91 * kick - 0.39 * leave * forward.z * swing
        },
        yaw,
        0.,
    ));
    pose.bend(j, goal, pole, heel);
    pose.fk(j + 3, Quat::IDENTITY);
}

impl Motion {
    pub(super) fn torso(
        &self,
        pose: &mut Pose,
        m: &Beat,
        movement: Vec3,
        limp: f32,
        breath: f32,
    ) -> f32 {
        use Family::*;
        let rig = pose.rig;
        let human = rig.family.is_none();
        let walk = self.speed;
        let pace = self.stride;
        let action = if m.ranged { m.aim } else { m.strike };
        let thrust = if m.ranged {
            m.strike * 0.38
        } else if human {
            m.press
        } else {
            m.strike
        };
        let alert = self.step.max(self.blocking);
        let idle = (1. - walk) * (1. - action) * (1. - self.weight) * (1. - alert);
        let shift = (m.t * 0.78).sin();
        let carry = if m.scholar {
            0.07
        } else if m.potion {
            -0.02
        } else {
            0.
        };
        let (hunch, crouch, tilt) = match rig.family {
            None => (0.114 + carry, 0.028, 0.052),
            Some(Goblin) => (0.29, 0.089, -0.052),
            Some(Zombie) => (0.27 + 0.09 * breath, 0.067, 0.10),
            Some(Skeleton) => (0.108, 0.068, -0.071),
            Some(Demon) => (0.18, 0.095, 0.022),
            Some(Troll) => (0.23, 0.082, -0.057),
            Some(Vampire) => (0.065, 0.038, 0.057),
            Some(Ghost) => (0.16, -0.053, 0.048),
            _ => (0., 0., 0.),
        };
        let biped = rig.clavicles[0].is_some();
        let flex = if biped { 1. } else { 0.33 };
        let sway = if rig.family == Some(Serpent) {
            0.16 * (m.t * 4.5).sin()
        } else {
            0.
        };
        let cycle = (pace * 2. + if human { -0.58 } else { 0. }).cos() * walk;
        let plant = pace.sin() * walk;
        let lead = pace.cos() * movement.z;
        let across = movement.x;
        let human_stance = f32::from(human) * (1. - walk);
        let brace = self.blocking;
        let ready = self.weight;
        let wind_up = if m.bow {
            0.99 * m.aim
        } else if m.ranged {
            0.15 * m.aim
        } else {
            -0.39 * ready.max(m.wind_up)
        };
        let drive = if m.ranged {
            0.11 * m.strike
        } else {
            (0.75 - 0.51 * m.overhead) * m.swing + 0.42 * thrust - 1.19 * m.bash
        };
        let tuck = 0.42 * self.kneel + 0.31 * m.roll;
        let bend = hunch + (0.127 + 0.194 * self.run) * movement.z - 0.39 * m.skid * m.stop_dir.z
            + 0.23 * self.spring
            + 0.24 * m.plunge
            + 0.29 * m.drive
            - 0.145 * m.rising
            - 0.14 * self.channel
            + 0.076 * alert
            + 0.145 * brace
            + tuck
            + 0.18 * m.hop
            + 0.018 * ready
            + 0.021 * breath
            + 0.03 * cycle
            + thrust * (0.14 + 0.23 * m.overhead)
            - 0.18 * m.recoil
            - 0.22 * m.wind_up
            + 0.44 * m.flinch.z;
        let settle = crouch
            + walk * (0.058 - crouch)
            + 0.041 * alert
            + 0.048 * brace
            + 0.053 * ready
            + 0.087 * thrust
            + 0.059 * m.recoil
            + 0.125 * m.skid
            + 0.167 * self.spring
            + 0.082 * m.plunge
            + 0.063 * self.channel
            + 0.29 * self.kneel
            + 0.19 * m.roll;
        let yaw = self.legs - 0.172 * lead - 0.16 * human_stance
            + 0.34 * drive
            + wind_up * 0.34
            + 0.17 * m.skid * self.brace_leg
            + 0.11 * self.channel
            - 0.17 * m.hop;
        let balance = if m.potion { -1. } else { 1. };
        let roll = 0.073 * plant + limp + tilt * idle * balance;
        let x = 0.035 * plant + human_stance * (shift * 0.021 + 0.065 * idle * balance)
            - 0.032 * across
            - 0.108 * m.stop_dir.x * m.skid
            + 0.125 * m.flinch.x;
        let z = -0.26 * hunch - 0.033 * alert - 0.093 * ready + 0.118 * thrust + 0.135 * m.press
            - 0.078 * m.wind_up
            + 0.134 * m.flinch.z
            - 0.19 * self.kneel
            - 0.125 * m.stop_dir.z * m.skid
            - 0.078 * self.spring
            + 0.092 * m.plunge;
        let y = 0.003 * breath + (0.022 + 0.039 * self.run) * cycle - settle;
        pose.bones[PELVIS].translation += vec3(x * flex, y * flex, z) * rig.unit;
        pose.bones[PELVIS].rotation = spin(vec3(bend * 0.46, yaw, roll) * flex);
        let shoulder_heading = (0.24 + 0.083 * self.run) * lead + wind_up + drive
            - 0.27 * brace
            - human_stance * (0.19 + 0.12 * alert)
            + 0.19 * m.gaze
            + 0.37 * self.channel
            + 0.27 * m.hop
            + 0.27 * m.flinch.x
            - 0.26 * m.skid * self.brace_leg
            + idle * 0.069 * shift
            + 0.13 * self.turn;
        let twist = shoulder_heading - yaw;
        let lateral = tilt * (1. - idle) - 0.074 * idle * balance - 0.071 * plant - 0.24 * across
            + 0.19 * m.skid * m.stop_dir.x
            - 0.24 * m.drive
            + 0.21 * m.plunge
            - 0.086 * self.turn
            + 0.13 * m.stun * (m.t * 20.).sin()
            - 0.43 * m.flinch.x
            + sway
            + limp * 0.45
            + 0.09 * ready;
        let arch = if biped { 0.067 + 0.013 * breath } else { 0. };
        pose.fk(
            SPINE,
            spin(vec3(0.24 * bend - arch, twist * 0.56, (lateral - roll) * 0.59) * flex),
        );
        pose.fk(
            CHEST,
            spin(vec3(0.30 * bend + arch, twist * 0.44, (lateral - roll) * 0.41) * flex),
        );
        let nod = -0.82 * bend * flex + 0.13 * self.kneel + 0.18 * thrust - 0.096 * m.recoil
            + 0.21 * m.flinch.z;
        let look = -0.92 * shoulder_heading * flex
            + idle * 0.12 * (m.t * 1.71).sin()
            + self.turn * 0.23
            + m.gaze;
        pose.fk(
            NECK,
            spin(vec3(
                0.34 * nod + 0.048 * flex,
                0.46 * look,
                0.49 * sway - 0.37 * lateral,
            )),
        );
        pose.fk(
            HEAD,
            spin(vec3(
                0.66 * nod - 0.047 * flex,
                0.54 * look,
                -0.47 * lateral + idle * 0.034 * shift,
            )),
        );
        bend * flex
    }

    pub(super) fn shoulder(
        &self,
        pose: &mut Pose,
        m: &Beat,
        side: usize,
        joint: usize,
        movement: Vec3,
    ) {
        let s = SIDES[side];
        let raise = if side == RIGHT {
            0.27 * self.weight + 0.17 * m.aim + 0.13 * m.cast
        } else {
            0.18 * self.blocking + 0.16 * m.cast
        };
        let advance = if side == RIGHT {
            0.24 * m.strike - 0.16 * self.weight + 0.21 * m.aim
        } else {
            0.24 * self.blocking - 0.19 * m.strike
        };
        let swing = (self.stride + 0.24).cos() * movement.z;
        let lift =
            raise - 0.046 + 0.046 * (m.t * 2.47 - 0.35).sin() + 0.128 * m.hop + 0.21 * m.drive
                - 0.147 * self.spring
                - 0.112 * s * (self.stride + 0.47).sin() * self.speed
                - 0.084 * m.recoil;
        let protract = 0.094 + advance - s * (0.19 + 0.113 * self.run) * swing
            + 0.031 * (m.t * 1.72 + s).sin()
            + 0.18 * self.channel
            - 0.13 * m.skid;
        pose.fk(joint, spin(vec3(0., -s * protract, s * lift)));
    }

    pub(super) fn archer_arm(&self, pose: &mut Pose, m: &Beat, side: usize, j: usize) {
        let chest = pose.bones[CHEST].translation;
        let human = pose.rig.family.is_none();
        let raise = m.aim * (1. - m.roll) * (1. - 0.65 * m.hop);
        let height = if human { 0.085 } else { 0.14 };
        let level = vec3(-0.118, height, 0.697 + 0.038 * m.bow_draw);
        let low = 0.062 * self.speed * (self.stride - 0.34).cos();
        let grip = chest + vec3(-0.39, -0.405 + low, 0.32 + low).lerp(level, raise);
        let bow = spin(vec3(0.07, -0.41, 0.82) * (1. - raise) + vec3(0., 0., 0.12));
        let (target, pole, tip) = if side == RIGHT {
            let palm = if human {
                vec3(-0.004, -0.03, 0.09)
            } else {
                Vec3::ZERO
            };
            (grip - bow * palm, vec3(-1., -1., -0.3), bow)
        } else {
            let pull = grip + vec3(0.054, 0.03, -0.31 - 0.365 * m.bow_draw);
            let prep = chest + vec3(0.331, -0.46 - low, 0.211 - low);
            let hand = prep
                .lerp(pull, raise)
                .lerp(chest + vec3(0.002, -0.19, 0.644), self.blocking);
            let rotation = spin(vec3(0.07, -1.14 * raise - 0.39 * self.blocking, -0.11));
            (hand, vec3(1., -0.59 + 0.98 * raise, -1.), rotation)
        };
        pose.bend(j, target, pole, tip);
        pose.fk(j + 3, Quat::IDENTITY);
    }

    pub(super) fn human_arm(
        &self,
        pose: &mut Pose,
        m: &Beat,
        side: usize,
        joint: usize,
        movement: Vec3,
    ) {
        let right = side == RIGHT;
        let s = SIDES[side];
        let walk = self.speed;
        let ready = self.step;
        let breath = (m.t * 2.47 - 0.6).sin();
        let chest = pose.bones[CHEST];
        let shoulder = pose.bones[pose.rig.clavicles[side].unwrap()]
            .transform_point(pose.rig.p(joint) - pose.rig.p(pose.rig.clavicles[side].unwrap()));
        let cycle = (self.stride - 0.28).cos();
        let counter = -cycle * s * movement.z * if !right && m.shield { 0.39 } else { 1. };
        let carry = if right {
            if m.potion { 0.079 } else { 0.045 }
        } else if m.shield {
            0.065
        } else {
            -0.093
        };
        let mut target = shoulder
            + vec3(
                s * (0.092 + 0.035 * ready + 0.021 * breath) - 0.073 * movement.x * s * cycle,
                -0.566 + carry + 0.12 * ready + 0.116 * walk + 0.097 * counter + 0.017 * breath,
                0.151 + carry + 0.116 * ready + 0.26 * counter + 0.032 * walk,
            );
        let pump = self.run * walk * (1. - 0.86 * m.aim);
        target += vec3(
            -0.052 * counter * s,
            0.146 + 0.126 * counter,
            0.132 * counter - 0.119,
        ) * pump;
        target += vec3(0.173 * s, 0.064, 0.13) * m.skid;
        let mut tip = if right {
            spin(vec3(
                0.25 - 0.39 * ready - 0.19 * counter,
                0.14 + 0.11 * breath,
                -0.13,
            ))
        } else {
            spin(vec3(0.067, -0.025 + 0.12 * counter, -0.09))
        };
        let pole = vec3(0.68 * s, -0.55, -1.);
        let load = self.weight;
        let strike = m.strike;
        let waist = pose.bones[PELVIS].translation;
        let aim = load.max(m.aim).max(strike);
        if right {
            if m.throwing {
                target = target.lerp(shoulder + vec3(-0.14, 0.192, -0.32), load);
                target = target.lerp(shoulder + vec3(-0.044, -0.037, 0.62), strike);
                tip = tip
                    .slerp(spin(vec3(-0.8, 0., 0.11)), load)
                    .slerp(spin(vec3(0.7, 0.44, 0.)), strike);
            } else if m.ranged {
                target = target.lerp(shoulder + vec3(0.098, -0.119, 0.415 + 0.19 * strike), aim);
                tip = tip.slerp(spin(vec3(0.55 - 0.33 * load, 0.59, 0.)), aim);
            } else {
                let weight = m.overhead;
                let wind = load.max(m.wind_up);
                target = target.lerp(shoulder + vec3(-0.13, 0.278, 0.015), wind);
                tip = tip.slerp(spin(vec3(-1.33, 0.34, -0.32)), wind);
                let slice = m.slice;
                let through = vec3(
                    0.15 + 0.53 * slice * (1. - weight),
                    -0.21 - 0.19 * slice - 0.07 * weight + 0.12 * (1. - m.press),
                    0.69 - 0.39 * slice.abs() * (1. - weight),
                );
                let cut = strike * (1. - wind) * (1. - m.bash);
                target = target.lerp(shoulder + through, cut);
                tip = tip.slerp(
                    spin(vec3(
                        0.72 + 0.39 * slice + 0.24 * weight,
                        0.49 + slice * 1.32 * (1. - weight),
                        -0.11 + 0.12 * slice,
                    )),
                    cut,
                );
                target = target.lerp(shoulder + vec3(-0.18, -0.33, -0.18), m.bash);
            }
        } else {
            let protect = self.blocking.max(m.bash);
            target += vec3(0.12, -0.014, -0.128) * strike + vec3(0.03, 0.062, 0.142) * load;
            if m.ranged {
                target += vec3(0.13, -0.19, -0.18) * aim;
                tip = tip.slerp(spin(vec3(-0.07, 0.61, -0.16)), aim);
            }
            tip = tip.slerp(spin(vec3(-0.083, 0.92, 0.13)), strike);
            target = target.lerp(
                chest.translation + vec3(0.002, -0.19, 0.644 + 0.24 * m.bash),
                protect,
            );
            tip = tip.slerp(spin(vec3(-0.16, -0.373, -0.022)), protect);
        }
        target = target.lerp(shoulder + vec3(0.09 * s, -0.068 + 0.10 * s, 0.53), m.cast);
        target = target.lerp(
            waist + vec3(0.16 * s, -0.038 + 0.092 * (m.t * 14. + s).sin(), 0.66),
            self.kneel,
        );
        target += vec3(0.221 * s, 0.157 + 0.121 * s, -0.19 * s) * m.hop;
        let ray = if right {
            vec3(-0.12, -0.019, 0.658)
        } else {
            vec3(0.219, -0.22, 0.18)
        };
        target = target.lerp(shoulder + ray, self.channel);
        tip = tip.slerp(spin(vec3(0.57, 0.59, 0.)), self.channel * f32::from(right));
        target = target.lerp(shoulder + vec3(0.38 * s, 0.33, -0.13), m.drive);
        tip = tip.slerp(spin(vec3(-1.19, 0.31, -0.36)), m.drive * f32::from(right));
        target = target.lerp(shoulder + vec3(s * 0.118, -0.49, 0.41), m.plunge);
        tip = tip.slerp(spin(vec3(1.12, 0.35, 0.)), m.plunge * f32::from(right));
        target = target.lerp(chest.translation + vec3(0.26 * s, 0.085, 0.29), m.roll);
        pose.bend(joint, target, pole, tip);
        pose.fk(joint + 3, Quat::IDENTITY);
    }
}
