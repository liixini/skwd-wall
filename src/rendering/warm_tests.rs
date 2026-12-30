use super::*;
use crate::frontend::headless;
use crate::rendering::programs::tests::created;

#[test]
#[ignore = "requires Vulkan adapter"]
fn warms_every_program() {
    created();
    let headless::Gpu { adapter, device, queue } = headless::Gpu::open(false);
    compile(&adapter, &device, queue).expect("warm run");
    assert_eq!(created(), Program::ALL);
}
