use git_koi::behavior::Behavior;
use git_koi::coat::KoiBody;

// The `_` arms below stop compiling if `#[non_exhaustive]` is ever removed.
// When you add a variant, add its arm here too. If one is missing, the `_` arm
// stays reachable and this check no longer works.
#[deny(unreachable_patterns)]
fn name_body(koi_body: KoiBody) -> &'static str {
    match koi_body {
        KoiBody::White => "white",
        KoiBody::Black => "black",
        KoiBody::Asagi => "asagi",
        KoiBody::Tea => "tea",
        KoiBody::Gold => "gold",
        KoiBody::Platinum => "platinum",
        _ => "a newer body",
    }
}

#[deny(unreachable_patterns)]
fn name_behavior(behavior: Behavior) -> &'static str {
    match behavior {
        Behavior::DeepRest => "deep rest",
        Behavior::Rest => "rest",
        Behavior::SurfaceFeeding => "surface feeding",
        Behavior::Dart => "dart",
        Behavior::Cruise => "cruise",
        _ => "a newer behavior",
    }
}

#[test]
fn callers_keep_the_released_bodies_when_the_list_grows() {
    let released_names = ["white", "black", "asagi", "tea", "gold", "platinum"];
    let listed_bodies: &[KoiBody] = KoiBody::ALL;
    assert!(listed_bodies.len() >= released_names.len());
    for (&koi_body, released_name) in listed_bodies.iter().zip(released_names) {
        assert_eq!(koi_body.to_string(), released_name);
        assert_eq!(name_body(koi_body), released_name);
    }
}

#[test]
fn callers_keep_the_released_behaviors_when_the_list_grows() {
    let released_names = ["deep rest", "rest", "surface feeding", "dart", "cruise"];
    let listed_behaviors: &[Behavior] = Behavior::ALL;
    assert!(listed_behaviors.len() >= released_names.len());
    for (&behavior, released_name) in listed_behaviors.iter().zip(released_names) {
        assert_eq!(behavior.to_string(), released_name);
        assert_eq!(name_behavior(behavior), released_name);
    }
}
