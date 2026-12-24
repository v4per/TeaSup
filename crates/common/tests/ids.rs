use teasup_common::{DeviceId, RequestId, SessionId};

#[test]
fn ids_are_stable() {
    let a = DeviceId::new();
    let b = DeviceId::new();
    assert_ne!(a, b);
    assert_eq!(a, a);
    assert_eq!(SessionId(1).get(), 1);
    assert_ne!(RequestId::new(), RequestId::new());
}
