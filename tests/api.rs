use zizz::VirtualTerminal;

#[test]
fn virtual_terminal_can_be_named() {
    let guard: Option<VirtualTerminal> = None;
    assert!(guard.is_none());
}
