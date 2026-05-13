//! Types d'erreur NDR

use std::fmt;

/// Résultat NDR avec notre type d'erreur
pub type NdrResult<T> = Result<T, NdrError>;

/// Toutes les erreurs possibles lors de la sérialisation/désérialisation NDR
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NdrError {
    /// Le buffer est trop petit pour l'opération demandée
    BufferOverflow {
        position: usize,
        needed: usize,
        capacity: usize,
    },

    /// Le buffer n'a pas assez de données à lire
    BufferUnderflow {
        position: usize,
        needed: usize,
        available: usize,
    },

    /// La valeur n'est pas alignée correctement
    AlignmentError {
        position: usize,
        required_alignment: usize,
    },

    /// Valeur de discriminant de l'union invalide
    InvalidUnionDiscriminant {
        discriminant: u32,
        expected: &'static [&'static str],
    },

    /// Caractère non-ASCII (NDR ne supporte que ASCII)
    NonAsciiCharacter(char),

    /// Format flottant non supporté (autre que IEEE)
    UnsupportedFloatFormat(crate::drep::FloatFormat),

    /// Pointeur NULL trouvé là où un référence pointer est requis
    NullPointerNotAllowed,

    /// Fin de pipe inattendue
    UnexpectedPipeEnd,

    /// Fonctionnalité non supportée par la syntaxe de transfert active
    UnsupportedTransferSyntaxFeature {
        syntax: &'static str,
        feature: &'static str,
    },

    /// DREP invalide pour la syntaxe de transfert active
    InvalidTransferSyntaxDrep { syntax: &'static str, drep: [u8; 4] },

    /// Compteur NDR invalide ou non représentable
    InvalidCount { value: u64, max: u64 },

    /// Erreur générique
    Other(String),
}

impl fmt::Display for NdrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferOverflow {
                position,
                needed,
                capacity,
            } => {
                write!(
                    f,
                    "Buffer overflow: need {} bytes at position {} (cap={})",
                    needed, position, capacity
                )
            }
            Self::BufferUnderflow {
                position,
                needed,
                available,
            } => {
                write!(
                    f,
                    "Buffer underflow: need {} bytes at position {} (have={})",
                    needed, position, available
                )
            }
            Self::AlignmentError {
                position,
                required_alignment,
            } => {
                write!(
                    f,
                    "Alignment error: position {} not aligned to {}",
                    position, required_alignment
                )
            }
            Self::InvalidUnionDiscriminant {
                discriminant,
                expected,
            } => {
                write!(
                    f,
                    "Invalid union discriminant: {} (expected: {:?})",
                    discriminant, expected
                )
            }
            Self::NonAsciiCharacter(c) => {
                write!(f, "Non-ASCII character '{}' (U+{:04X})", c, *c as u32)
            }
            Self::UnsupportedFloatFormat(fmt) => {
                write!(
                    f,
                    "Unsupported float format: {:?} (only IEEE is implemented)",
                    fmt
                )
            }
            Self::NullPointerNotAllowed => {
                write!(f, "NULL pointer found where reference pointer is required")
            }
            Self::UnexpectedPipeEnd => {
                write!(f, "Unexpected end of pipe stream")
            }
            Self::UnsupportedTransferSyntaxFeature { syntax, feature } => {
                write!(f, "{} does not support {}", syntax, feature)
            }
            Self::InvalidTransferSyntaxDrep { syntax, drep } => {
                write!(f, "Invalid DREP {:?} for {}", drep, syntax)
            }
            Self::InvalidCount { value, max } => {
                write!(f, "Invalid NDR count {} (max={})", value, max)
            }
            Self::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for NdrError {}

impl From<String> for NdrError {
    fn from(msg: String) -> Self {
        Self::Other(msg)
    }
}

impl From<&str> for NdrError {
    fn from(msg: &str) -> Self {
        Self::Other(msg.to_string())
    }
}
