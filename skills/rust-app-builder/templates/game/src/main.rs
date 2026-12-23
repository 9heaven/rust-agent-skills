use bevy::prelude::*;

#[derive(Component)]
struct Velocity(Vec3);

#[derive(Component, Default)]
#[require(Transform)]
struct Player;

struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(FixedUpdate, step);
    }
}

fn spawn(mut commands: Commands) {
    commands.spawn((Player, Velocity(Vec3::X * 60.0)));
}

fn step(time: Res<Time>, mut movers: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut movers {
        transform.translation += velocity.0 * time.delta_secs();
    }
}

fn main() {
    let mut app = App::new();
    #[cfg(feature = "client")]
    app.add_plugins(DefaultPlugins);
    #[cfg(not(feature = "client"))]
    app.add_plugins(MinimalPlugins);
    app.add_plugins(GamePlugin).run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};

    #[test]
    fn player_moves_one_unit_per_tick() {
        let mut app = App::new();
        app.add_plugins((TimePlugin, GamePlugin))
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
        app.update(); // first update only starts the clock
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let x = world
            .query_filtered::<&Transform, With<Player>>()
            .single(world)
            .unwrap()
            .translation
            .x;
        assert!((x - 3.0).abs() < 1e-3, "x = {x}");
    }
}
