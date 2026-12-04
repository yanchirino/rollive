use rollive_desktop::virtual_camera::{
    CameraFacts, ExtensionApproval, VirtualCameraHandle, VirtualCameraState, VirtualCameraStatus,
    facts, parse_extension_list,
};
use rollive_setup::VirtualCameraOutput;

const READY: CameraFacts = CameraFacts {
    supported: true,
    signed: true,
    approval: ExtensionApproval::Enabled,
    active: false,
};

#[test]
fn the_state_follows_the_installation_steps() {
    assert_eq!(READY.state(), VirtualCameraState::Ready);
    let cases = [
        (
            CameraFacts {
                supported: false,
                ..READY
            },
            VirtualCameraState::Unavailable,
        ),
        (
            CameraFacts {
                signed: false,
                ..READY
            },
            VirtualCameraState::RequiresSigning,
        ),
        (
            CameraFacts {
                approval: ExtensionApproval::Missing,
                ..READY
            },
            VirtualCameraState::NotInstalled,
        ),
        (
            CameraFacts {
                approval: ExtensionApproval::AwaitingApproval,
                ..READY
            },
            VirtualCameraState::AwaitingApproval,
        ),
        (
            CameraFacts {
                active: true,
                ..READY
            },
            VirtualCameraState::Active,
        ),
    ];
    for (facts, state) in cases {
        assert_eq!(facts.state(), state);
    }
}

#[test]
fn the_system_listing_tells_approval() {
    let enabled =
        "1 extension(s)\n*\t*\tTEAM\tcom.rollive.app.camera (1.0/1)\tRollive\t[activated enabled]";
    assert_eq!(parse_extension_list(enabled), ExtensionApproval::Enabled);
    let waiting =
        "\t*\tTEAM\tcom.rollive.app.camera (1.0/1)\tRollive\t[activated waiting for user]";
    assert_eq!(
        parse_extension_list(waiting),
        ExtensionApproval::AwaitingApproval
    );
    let gone =
        "\t\tTEAM\tcom.rollive.app.camera (1.0/1)\tRollive\t[terminated waiting to uninstall]";
    assert_eq!(parse_extension_list(gone), ExtensionApproval::Missing);
    assert_eq!(parse_extension_list(""), ExtensionApproval::Missing);
}

#[test]
fn an_unsigned_build_requires_signing() {
    let handle = VirtualCameraHandle::default();
    assert!(!handle.is_on());
    handle.set_on(true);
    assert!(handle.is_on());
    let current = VirtualCameraStatus::of(facts(false), VirtualCameraOutput::Preview);
    let expected = if cfg!(target_os = "macos") {
        VirtualCameraState::RequiresSigning
    } else {
        VirtualCameraState::Unavailable
    };
    assert_eq!(current.state, expected);
    assert!(!current.available && !current.active);
    assert_eq!(current.output, VirtualCameraOutput::Preview);
    let active = VirtualCameraStatus::of(
        CameraFacts {
            active: true,
            ..READY
        },
        VirtualCameraOutput::Program,
    );
    assert!(active.available && active.active);
}

#[test]
#[ignore = "needs the signed camera extension installed and approved"]
fn an_installed_extension_is_ready() {
    assert!(matches!(
        VirtualCameraStatus::of(facts(false), VirtualCameraOutput::Program).state,
        VirtualCameraState::Ready
    ));
}
