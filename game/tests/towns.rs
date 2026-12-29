//! What towns share stands where people can use it.
use bellward_effects::{
    sim::{Server, WORLD, foot, land::depth_at, trade::CHESTS},
    terrain::TERRAIN,
};
use glam::{Vec2, vec2};

#[test]
fn a_chest_stands_in_the_village_and_near_every_circle() {
    let _ = Server::village();
    let near = |at: Vec2| CHESTS.iter().any(|c| c.distance(at) < 16.);
    assert!(near(vec2(44., 1.)));
    for (name, at, _) in &TERRAIN.circles {
        assert!(near(*at), "{name}");
    }
    for c in CHESTS.iter() {
        for side in [-1., 0., 1.] {
            let front = *c + vec2(side, 1.6);
            assert!(foot::walkable(front), "{c}: {front}");
            // In Stilltown it stands on boards over the water.
            let feet = WORLD.stand(front, 0.);
            assert_eq!(depth_at(front, feet), 0., "{c}: {front} is wet");
        }
    }
}
