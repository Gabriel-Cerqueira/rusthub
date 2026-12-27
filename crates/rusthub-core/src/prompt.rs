//! Utilitario compartilhado para confirmacao interativa na CLI (`[y/N]`).

use std::io::{self, Write};

/// Solicita confirmacao ao usuario via `stdin`, aceitando `"y"`, `"yes"`, `"s"` ou `"sim"`.
pub fn confirm_prompt(message: &str) -> io::Result<bool> {
    print!("{message} [y/N]: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(is_affirmative(&input))
}

/// Avalia se a resposta textual representa confirmacao positiva.
pub fn is_affirmative(raw: &str) -> bool {
    matches!(
        raw.trim().to_lowercase().as_str(),
        "y" | "yes" | "s" | "sim"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_affirmative() {
        assert!(is_affirmative("y"));
        assert!(is_affirmative(" Y \n"));
        assert!(is_affirmative("yes"));
        assert!(is_affirmative("s"));
        assert!(is_affirmative("Sim"));
        assert!(!is_affirmative("n"));
        assert!(!is_affirmative("no"));
        assert!(!is_affirmative(""));
    }
}
