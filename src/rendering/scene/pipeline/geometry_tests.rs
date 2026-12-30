use super::place_instances;
use crate::contracts::rendering::{HOLE, INSTANCE_FLAGS, InstanceRaw};

#[test]
fn embedded_scene_origin() {
    let instance = InstanceRaw {
        rect: [100.0, 80.0, 30.0, 20.0],
        shape: [24.0, 0.0, 0.0, 0.0],
        ..InstanceRaw::default()
    };
    let instances = [instance];
    let placed = place_instances(&instances, 2.0, [40.0, 25.0]);
    assert_eq!(placed[0].rect, [280.0, 210.0, 60.0, 40.0]);
    assert_eq!(placed[0].shape[0], 48.0);
}

#[test]
fn hole_follows_scene() {
    let mut instance = InstanceRaw { quad_l: [100.0, 80.0, 30.0, 0.0], ..InstanceRaw::default() };
    instance.misc[INSTANCE_FLAGS] = HOLE;
    let instances = [instance];
    let placed = place_instances(&instances, 2.0, [40.0, 25.0]);
    assert_eq!(placed[0].quad_l, [280.0, 210.0, 60.0, 0.0]);
}
