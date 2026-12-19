use super::*;

#[derive(Default)]
pub(crate) struct Sky {
    pub rain: f32,
    pub moon: f32,
    pub sunset: f32,
    pub gloom: f32,
}

impl Sky {
    pub fn over(g: &Game) -> Self {
        let (gloom, fade) = match g.phase {
            Phase::Prepare => (0., 0.),
            Phase::Omen => {
                let t = (g.elapsed / g.voice().2).min(1.);
                (t, t)
            }
            Phase::Siege => (0.34 + 0.66 * (1. - g.elapsed * 0.48).max(0.), 1.),
            Phase::Restore => (
                0.34 * (1. - g.elapsed).max(0.),
                (1. - g.elapsed * 0.63).max(0.),
            ),
            Phase::Fallen => (0.7, 1.),
        };
        let strength = fade * fade * (3. - 2. * fade);
        let mut sky = Self { gloom, ..default() };
        match g.wave % 10 {
            2 | 5 => sky.rain = strength,
            3 | 7 | 9 => sky.moon = strength,
            0 | 4 | 6 | 8 => sky.sunset = strength,
            _ => (),
        }
        sky
    }

    pub fn lamplight(&self) -> f32 {
        (self.moon + 0.62 * self.rain + 0.3 * self.sunset).max(self.gloom * 0.41)
    }
}

pub(super) fn daylight(
    g: Res<Game>,
    mut sun: Single<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut rim: Single<&mut DirectionalLight, Without<Sun>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    library: Res<Library>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Sky {
        gloom,
        rain,
        moon,
        sunset,
    } = Sky::over(&g);
    let mix = |base: Vec3, storm, night, dusk| {
        let rgb = base.lerp(storm, rain).lerp(night, moon).lerp(dusk, sunset);
        Color::srgb(rgb.x, rgb.y, rgb.z)
    };
    let (sun, direction) = &mut *sun;
    sun.color = mix(
        vec3(1., 0.914, 0.804),
        vec3(0.74, 0.89, 1.),
        vec3(0.51, 0.68, 1.),
        vec3(1., 0.64, 0.35),
    );
    sun.illuminance =
        5410. * (1. - 0.95 * gloom) * (1. - 0.55 * rain - 0.57 * moon + 0.36 * sunset);
    let angle = vec3(
        -5.4,
        6.1 - 3.52 * sunset + 1.6 * rain,
        2.2 - 5.6 * sunset - 4.4 * moon,
    );
    direction.set_if_neq(Transform::from_translation(angle).looking_at(Vec3::ZERO, Vec3::Y));
    rim.color = mix(
        vec3(0.67, 0.82, 1.),
        vec3(0.68, 0.98, 1.),
        vec3(0.53, 0.86, 1.),
        vec3(1., 0.71, 0.68),
    );
    rim.illuminance = 1580. - 210. * moon + 360. * rain;
    ambient.brightness = 1140. * (1. - 0.39 * gloom) * (1. - 0.28 * moon - 0.11 * sunset);
    ambient.color = mix(
        vec3(0.79 - 0.33 * gloom, 0.86 - 0.28 * gloom, 1.),
        vec3(0.57, 0.78, 0.91),
        vec3(0.57, 0.62, 1.),
        vec3(0.92, 0.68, 0.85),
    );
    let surface = &library.terrain;
    let roughness = 0.95 - rain * 0.57;
    if materials
        .get(surface)
        .is_some_and(|m| m.perceptual_roughness != roughness)
        && let Some(m) = materials.get_mut(surface)
    {
        m.perceptual_roughness = roughness;
        m.reflectance = 0.14 + rain * 0.36;
    }
}
