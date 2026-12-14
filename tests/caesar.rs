use std::process::Command;

fn caesar(word: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_sugarmantra"))
        .args(["--caesar", "--dict", "tests/caesar.txt", word])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn finds_anagrams_after_rotation() {
    let output = caesar("fat");
    assert!(output.contains("= 00\nfat\n"), "{output}");
    assert!(output.contains("= 24\ndry\n"), "{output}");
}

#[test]
fn preserves_repeated_letters_on_last_rotation() {
    let output = caesar("Bee");
    assert!(output.contains("= 25\nadd\n"), "{output}");
}
