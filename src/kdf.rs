use crate::ports::{KdfService, KeyDerivation};

/// The KDF roles required by [`MnemonicGenerator`](crate::MnemonicGenerator).
///
/// This set is assembled by the composition root and injected into the service.
/// Both roles are required at construction time, so a missing KDF is impossible
/// after the generator exists.
pub struct KdfSet {
    password: Box<dyn KeyDerivation + Send + Sync>,
    rng: Box<dyn KeyDerivation + Send + Sync>,
}

impl KdfSet {
    /// Build a complete set of KDF roles.
    ///
    /// `password` is used for passphrase/hybrid derivation; `rng` is used for
    /// entropy mixing. The arguments are deliberately positional because both
    /// roles are mandatory and the call site is the composition root.
    pub fn new<P, R>(password: P, rng: R) -> Self
    where
        P: KeyDerivation + Send + Sync + 'static,
        R: KeyDerivation + Send + Sync + 'static,
    {
        Self {
            password: Box::new(password),
            rng: Box::new(rng),
        }
    }
}

impl KdfService for KdfSet {
    fn password(&self) -> &dyn KeyDerivation {
        self.password.as_ref()
    }

    fn rng(&self) -> &dyn KeyDerivation {
        self.rng.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    struct Fill(u8);

    impl KeyDerivation for Fill {
        fn derive(&self, _input: &[u8], output: &mut [u8]) -> Result<()> {
            output.fill(self.0);
            Ok(())
        }
    }

    #[test]
    fn exposes_distinct_password_and_rng_roles() {
        let kdfs = KdfSet::new(Fill(1), Fill(2));
        let mut password = [0_u8; 1];
        let mut rng = [0_u8; 1];
        kdfs.password().derive(b"", &mut password).unwrap();
        kdfs.rng().derive(b"", &mut rng).unwrap();
        assert_eq!(password, [1]);
        assert_eq!(rng, [2]);
    }
}
