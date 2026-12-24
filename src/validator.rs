use crate::countries::{ALPHANUMERIC, DIGIT, UPPERCASE, country_format};
use crate::error::ValidationError;
use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

/// Maximum input length to prevent DoS via memory exhaustion.
/// Longest IBAN is 33 chars (RU). With whitespace, allow generous margin.
const MAX_INPUT_LENGTH: usize = 256;

/// Validates an IBAN string.
///
/// Whitespace characters are ignored. The input is case-insensitive.
///
/// # Examples
///
/// ```
/// use iban_check::validate;
///
/// assert!(validate("DE89370400440532013000").is_ok());
/// assert!(validate("DE89 3704 0044 0532 0130 00").is_ok());
/// assert!(validate("invalid").is_err());
/// ```
pub fn validate(iban: &str) -> Result<(), ValidationError> {
    validate_cow(iban).map(|_| ())
}

/// Validates an IBAN and returns the sanitized, normalized string as a `Cow<str>`.
///
/// This internal function is shared by [`validate`] and [`Iban::new`] to avoid
/// redundant sanitization. On the fast path (already uppercase, no whitespace),
/// this performs zero allocations.
fn validate_cow(iban: &str) -> Result<Cow<'_, str>, ValidationError> {
    // Security: reject unreasonably long inputs before any allocation
    if iban.len() > MAX_INPUT_LENGTH {
        return Err(ValidationError::InvalidLength {
            expected: MAX_INPUT_LENGTH,
            found: iban.len(),
        });
    }

    // Check if sanitization is needed (whitespace removal or case conversion)
    let needs_sanitization = iban
        .chars()
        .any(|c| c.is_whitespace() || c.is_ascii_lowercase());

    let cow: Cow<'_, str> = if needs_sanitization {
        let normalized: String = iban
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_uppercase())
            .collect();
        Cow::Owned(normalized)
    } else {
        Cow::Borrowed(iban)
    };

    let s = cow.as_ref();

    // Empty check
    if s.is_empty() {
        return Err(ValidationError::Empty);
    }

    // Minimum length check (need at least country code + check digits + 1 BBAN char = 5)
    if s.len() < 5 {
        return Err(ValidationError::InvalidLength {
            expected: 5,
            found: s.len(),
        });
    }

    let bytes = s.as_bytes();
    let format = country_format([bytes[0], bytes[1]]).ok_or(ValidationError::InvalidCountryCode)?;

    if bytes.len() != format.iban_length {
        return Err(ValidationError::InvalidLength {
            expected: format.iban_length,
            found: bytes.len(),
        });
    }

    for (position, &b) in bytes[2..4].iter().enumerate() {
        if !b.is_ascii_digit() {
            return Err(invalid_character(s, position + 2));
        }
    }

    let mut remainder = 0u32;

    for (index, &b) in bytes[4..].iter().enumerate() {
        let valid = match format.bban[index] {
            DIGIT => b.is_ascii_digit(),
            UPPERCASE => b.is_ascii_uppercase(),
            ALPHANUMERIC => b.is_ascii_alphanumeric(),
            _ => unreachable!("country patterns are checked at compile time"),
        };
        if !valid {
            return Err(invalid_character(s, index + 4));
        }
        remainder = mod97_byte(remainder, b);
    }

    for &b in &bytes[..4] {
        remainder = mod97_byte(remainder, b);
    }

    if remainder != 1 {
        return Err(ValidationError::InvalidChecksum);
    }

    Ok(cow)
}

fn invalid_character(s: &str, position: usize) -> ValidationError {
    ValidationError::InvalidCharacter {
        character: s[position..]
            .chars()
            .next()
            .expect("position is within the IBAN"),
        position,
    }
}

fn mod97_byte(remainder: u32, b: u8) -> u32 {
    if b.is_ascii_digit() {
        (remainder * 10 + (b - b'0') as u32) % 97
    } else {
        let value = (b - b'A' + 10) as u32;
        (remainder * 100 + value) % 97
    }
}

/// Parsed and validated IBAN.
///
/// This type guarantees that the underlying string is a valid IBAN.
/// It can only be constructed through validation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Iban(String);

impl Iban {
    /// Attempts to parse and validate an IBAN string.
    ///
    /// # Examples
    ///
    /// ```
    /// use iban_check::Iban;
    ///
    /// let iban = Iban::new("DE89370400440532013000").unwrap();
    /// ```
    pub fn new(iban: &str) -> Result<Self, ValidationError> {
        validate_cow(iban).map(|cow| Iban(cow.into_owned()))
    }

    /// Returns the country code (first two characters).
    pub fn country_code(&self) -> &str {
        // Safe: Iban is only constructible through validation which ensures len >= 5
        &self.0[0..2]
    }

    /// Returns the check digits (characters 2-4).
    pub fn check_digits(&self) -> &str {
        // Safe: Iban is only constructible through validation which ensures len >= 5
        &self.0[2..4]
    }

    /// Returns the BBAN (Basic Bank Account Number) portion.
    pub fn bban(&self) -> &str {
        // Safe: Iban is only constructible through validation which ensures len >= 5
        &self.0[4..]
    }

    /// Returns the full IBAN string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Iban {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Iban {
    type Err = ValidationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_registry_examples() {
        let examples = [
            "AD1200012030200359100100",
            "AE070331234567890123456",
            "AL47212110090000000235698741",
            "AT611904300234573201",
            "AZ21NABZ00000000137010001944",
            "BA391290079401028494",
            "BE68539007547034",
            "BG80BNBG96611020345678",
            "BH67BMAG00001299123456",
            "BI4210000100010000332045181",
            "BR6699999A03000010009795493C1",
            "BY13NBRB3600900000002Z00AB00",
            "CH9300762011623852957",
            "CR05015202001026284066",
            "CY17002001280000001200527600",
            "CZ6508000000192000145399",
            "DE89370400440532013000",
            "DJ2100010000000154000100186",
            "DK5000400440116243",
            "DO28BAGR00000001212453611324",
            "EE382200221020145685",
            "EG380019000500000000263180002",
            "ES9121000418450200051332",
            "FI2112345600000785",
            "FK88SC123456789012",
            "FO6264600001631634",
            "FR1420041010050500013M02606",
            "GB29NWBK60161331926819",
            "GE29NB0000000101904917",
            "GI75NWBK000000007099453",
            "GL8964710001000206",
            "GR1601101250000000012300695",
            "GT82TRAJ01020000001210029690",
            "HN88CABF00000000000250005469",
            "HR1210010051863000160",
            "HU42117730161111101800000000",
            "IE29AIBK93115212345678",
            "IL620108000000099999999",
            "IQ98NBIQ850123456789012",
            "IS140159260076545510730339",
            "IT60X0542811101000000123456",
            "JO94CBJO0010000000000131000302",
            "KW81CBKU0000000000001234560101",
            "KZ86125KZT5004100100",
            "LB62099900000001001901229114",
            "LC55HEMM000100010012001200023015",
            "LI21088100002324013AA",
            "LT121000011101001000",
            "LU280019400644750000",
            "LV80BANK0000435195001",
            "LY83002048000020100120361",
            "MC5811222000010123456789030",
            "MD24AG000225100013104168",
            "ME25505000012345678951",
            "MK07250120000058984",
            "MN121234123456789123",
            "MR1300020001010000123456753",
            "MT84MALT011000012345MTLCAST001S",
            "MU17BOMM0101101030300200000MUR",
            "NI45BAPR00000013000003558124",
            "NL91ABNA0417164300",
            "NO9386011117947",
            "OM810180000001299123456",
            "PK36SCBL0000001123456702",
            "PL61109010140000071219812874",
            "PS92PALS000000000400123456702",
            "PT50000201231234567890154",
            "QA58DOHB00001234567890ABCDEFG",
            "RO49AAAA1B31007593840000",
            "RS35260005601001611379",
            "RU0304452522540817810538091310419",
            "SA0380000000608010167519",
            "SC18SSCB11010000000000001497USD",
            "SD2129010501234001",
            "SE4550000000058398257466",
            "SI56263300012039086",
            "SK3112000000198742637541",
            "SM86U0322509800000000270100",
            "SO211000001001000100141",
            "ST23000100010051845310146",
            "SV62CENR00000000000000700025",
            "TL380080012345678910157",
            "TN5910006035183598478831",
            "TR330006100519786457841326",
            "UA213223130000026007233566001",
            "VA59001123000012345678",
            "VG96VPVG0000012345678901",
            "XK051212012345678906",
            "YE15CBYE0001018861234567891234",
        ];

        assert_eq!(examples.len(), 89);
        for (index, iban) in examples.into_iter().enumerate() {
            assert!(
                validate(iban).is_ok(),
                "SWIFT registry example {index} failed"
            );
        }
    }

    // 7.2 Invalid Checksums
    #[test]
    fn test_invalid_checksum() {
        assert_eq!(
            validate("DE89370400440532013001"),
            Err(ValidationError::InvalidChecksum)
        );
        assert_eq!(
            validate("GB82WEST12345698765433"),
            Err(ValidationError::InvalidChecksum)
        );
    }

    // 7.3 Wrong Length for Known Country
    #[test]
    fn test_wrong_length() {
        assert_eq!(
            validate("DE8937040044053201300"),
            Err(ValidationError::InvalidLength {
                expected: 22,
                found: 21,
            })
        );
        assert_eq!(
            validate("GB82WEST1234569876543"),
            Err(ValidationError::InvalidLength {
                expected: 22,
                found: 21,
            })
        );
        assert_eq!(
            validate("FR1420041010050500013M0260"),
            Err(ValidationError::InvalidLength {
                expected: 27,
                found: 26,
            })
        );
    }

    // 7.4 Unknown Country Code
    #[test]
    fn test_unknown_country() {
        assert_eq!(
            validate("XX89370400440532013000"),
            Err(ValidationError::InvalidCountryCode)
        );
        assert_eq!(
            validate("ZZ1420041010050500013M02606"),
            Err(ValidationError::InvalidCountryCode)
        );
    }

    // 7.5 Invalid Characters
    #[test]
    fn test_with_whitespace() {
        // Should be sanitized
        assert!(validate("DE89 3704 0044 0532 0130 00").is_ok());
    }

    #[test]
    fn test_invalid_characters() {
        assert_eq!(
            validate("DE89.37040044053201300"),
            Err(ValidationError::InvalidCharacter {
                character: '.',
                position: 4,
            })
        );
    }

    #[test]
    fn test_invalid_characters_later() {
        assert_eq!(
            validate("GB82WEST1234569876543!"),
            Err(ValidationError::InvalidCharacter {
                character: '!',
                position: 21,
            })
        );
    }

    // 7.6 Case Insensitivity
    #[test]
    fn test_lowercase() {
        assert!(validate("de89370400440532013000").is_ok());
    }

    #[test]
    fn test_mixed_case() {
        assert!(validate("De89370400440532013000").is_ok());
        assert!(validate("gB82WEST12345698765432").is_ok());
    }

    // 7.7 Whitespace Handling
    #[test]
    fn test_leading_whitespace() {
        assert!(validate(" DE89370400440532013000").is_ok());
    }

    #[test]
    fn test_trailing_whitespace() {
        assert!(validate("DE89370400440532013000\n").is_ok());
    }

    #[test]
    fn test_tabs_and_newlines() {
        assert!(validate("DE89\t3704\n0044 0532\t0130\n00").is_ok());
    }

    // 7.8 Empty Input
    #[test]
    fn test_empty() {
        assert_eq!(validate(""), Err(ValidationError::Empty));
    }

    #[test]
    fn test_whitespace_only() {
        assert_eq!(validate("   "), Err(ValidationError::Empty));
    }

    #[test]
    fn test_tabs_only() {
        assert_eq!(validate("\t\n"), Err(ValidationError::Empty));
    }

    // 7.9 Edge Cases
    #[test]
    fn test_single_char() {
        assert_eq!(
            validate("D"),
            Err(ValidationError::InvalidLength {
                expected: 5,
                found: 1,
            })
        );
    }

    #[test]
    fn test_three_chars() {
        assert_eq!(
            validate("DE8"),
            Err(ValidationError::InvalidLength {
                expected: 5,
                found: 3,
            })
        );
    }

    #[test]
    fn test_country_code_only() {
        assert_eq!(
            validate("DE"),
            Err(ValidationError::InvalidLength {
                expected: 5,
                found: 2,
            })
        );
    }

    #[test]
    fn test_four_chars() {
        assert_eq!(
            validate("DE89"),
            Err(ValidationError::InvalidLength {
                expected: 5,
                found: 4,
            })
        );
    }

    // Iban type tests
    #[test]
    fn test_iban_new_valid() {
        let iban = Iban::new("DE89370400440532013000").unwrap();
        assert_eq!(iban.as_str(), "DE89370400440532013000");
        assert_eq!(iban.country_code(), "DE");
        assert_eq!(iban.check_digits(), "89");
        assert_eq!(iban.bban(), "370400440532013000");
    }

    #[test]
    fn test_iban_new_invalid() {
        assert!(Iban::new("DE89").is_err());
        assert!(Iban::new("XX89370400440532013000").is_err());
        assert!(Iban::new("DE89370400440532013001").is_err());
    }

    #[test]
    fn test_iban_from_str() {
        let iban: Iban = "DE89370400440532013000".parse().unwrap();
        assert_eq!(iban.as_str(), "DE89370400440532013000");
    }

    #[test]
    fn test_iban_display() {
        let iban = Iban::new("DE89370400440532013000").unwrap();
        assert_eq!(format!("{}", iban), "DE89370400440532013000");
    }

    #[test]
    fn test_iban_equality() {
        let iban1 = Iban::new("DE89370400440532013000").unwrap();
        let iban2 = Iban::new("de89370400440532013000").unwrap();
        assert_eq!(iban1, iban2);
    }

    // New tests for security and performance fixes

    #[test]
    fn test_input_too_long() {
        let long_input = "A".repeat(257);
        assert_eq!(
            validate(&long_input),
            Err(ValidationError::InvalidLength {
                expected: MAX_INPUT_LENGTH,
                found: 257,
            })
        );
    }

    #[test]
    fn test_input_at_max_length_with_whitespace() {
        // 22 chars IBAN + lots of whitespace = still ok if total <= 256
        // The IBAN itself must be valid (checksum correct)
        let iban = "DE89370400440532013000";
        let with_ws = format!("{} {}", iban, " ".repeat(200));
        assert!(validate(&with_ws).is_ok());
    }

    #[test]
    fn test_clone_validation_error() {
        let err = ValidationError::InvalidChecksum;
        let cloned = err.clone();
        assert_eq!(err, cloned);
    }

    #[test]
    fn test_iban_clone() {
        let iban1 = Iban::new("DE89370400440532013000").unwrap();
        let iban2 = iban1.clone();
        assert_eq!(iban1, iban2);
    }

    #[test]
    fn test_bban_structure() {
        assert_eq!(
            validate("DE8937040044053201300A"),
            Err(ValidationError::InvalidCharacter {
                character: 'A',
                position: 21,
            })
        );
        assert_eq!(
            validate("GB821EST12345698765432"),
            Err(ValidationError::InvalidCharacter {
                character: '1',
                position: 4,
            })
        );
        assert_eq!(
            validate("MU17BOMM01011010303002000001UR"),
            Err(ValidationError::InvalidCharacter {
                character: '1',
                position: 27,
            })
        );
    }

    #[test]
    fn test_check_digits_must_be_numeric() {
        assert_eq!(
            validate("DE8A370400440532013000"),
            Err(ValidationError::InvalidCharacter {
                character: 'A',
                position: 3,
            })
        );
    }

    #[test]
    fn test_non_ascii_input() {
        assert_eq!(
            validate("É89370400440532013000"),
            Err(ValidationError::InvalidCountryCode)
        );
        assert_eq!(
            validate("DE89Ä7040044053201300"),
            Err(ValidationError::InvalidCharacter {
                character: 'Ä',
                position: 4,
            })
        );
    }
}
