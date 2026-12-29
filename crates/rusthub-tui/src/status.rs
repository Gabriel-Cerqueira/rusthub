//! Mensagens temporárias com tempo de expiração exibidas na barra de status.

use std::time::{Duration, Instant};

/// Armazena a última mensagem de status junto ao instante de criação.
#[derive(Debug, Default)]
pub struct StatusToast {
    inner: Option<(String, Instant)>,
}

impl StatusToast {
    pub fn new() -> Self {
        Self { inner: None }
    }

    pub fn with_message<S: Into<String>>(msg: S) -> Self {
        Self {
            inner: Some((msg.into(), Instant::now())),
        }
    }

    pub fn set<S: Into<String>>(&mut self, msg: S) {
        self.inner = Some((msg.into(), Instant::now()));
    }

    pub fn clear(&mut self) {
        self.inner = None;
    }

    /// Retorna a mensagem se ela ainda estiver dentro da janela `ttl`.
    pub fn active(&self, ttl: Duration) -> Option<&str> {
        let (msg, created_at) = self.inner.as_ref()?;
        if created_at.elapsed() < ttl {
            Some(msg.as_str())
        } else {
            None
        }
    }

    /// Retorna a mensagem mais recente independentemente do tempo decorrido.
    pub fn latest(&self) -> Option<&str> {
        self.inner.as_ref().map(|(msg, _)| msg.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_toast_lifecycle() {
        let mut toast = StatusToast::new();
        assert_eq!(toast.latest(), None);

        toast.set("Atualizado");
        assert_eq!(toast.active(Duration::from_secs(5)), Some("Atualizado"));
        assert_eq!(toast.active(Duration::from_nanos(0)), None);

        toast.clear();
        assert_eq!(toast.latest(), None);
    }
}
