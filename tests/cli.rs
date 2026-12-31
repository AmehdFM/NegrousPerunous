use std::process::Command;

#[test]
fn muestra_saludo() {
    let output = Command::new(env!("CARGO_BIN_EXE_NegrousPerunous"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, "¡Hola desde NegrousPerunous!\n".as_bytes());
}
