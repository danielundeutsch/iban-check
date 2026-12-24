pub(super) const DIGIT: u8 = 1;
pub(super) const UPPERCASE: u8 = 2;
pub(super) const ALPHANUMERIC: u8 = 3;

const MAX_BBAN_LENGTH: usize = 30;

pub(super) struct CountryFormat {
    pub(super) code: [u8; 2],
    pub(super) iban_length: usize,
    pub(super) bban: [u8; MAX_BBAN_LENGTH],
}

impl CountryFormat {
    const fn new(code: &str, iban_length: usize, pattern: &str) -> Self {
        let code = code.as_bytes();
        assert!(code.len() == 2);

        Self {
            code: [code[0], code[1]],
            iban_length,
            bban: compile_pattern(pattern, iban_length - 4),
        }
    }
}

const fn compile_pattern(pattern: &str, expected_length: usize) -> [u8; MAX_BBAN_LENGTH] {
    let bytes = pattern.as_bytes();
    let mut classes = [0; MAX_BBAN_LENGTH];
    let mut input_index = 0;
    let mut output_index = 0;

    while input_index < bytes.len() {
        let mut count = 0;
        while input_index < bytes.len() && bytes[input_index].is_ascii_digit() {
            count = count * 10 + (bytes[input_index] - b'0') as usize;
            input_index += 1;
        }

        assert!(count > 0 && input_index + 1 < bytes.len() && bytes[input_index] == b'!');
        let class = match bytes[input_index + 1] {
            b'n' => DIGIT,
            b'a' => UPPERCASE,
            b'c' => ALPHANUMERIC,
            _ => panic!("invalid IBAN registry character class"),
        };
        input_index += 2;

        assert!(output_index + count <= expected_length);
        let end = output_index + count;
        while output_index < end {
            classes[output_index] = class;
            output_index += 1;
        }
    }

    assert!(output_index == expected_length);
    classes
}

pub(super) fn country_format(country_code: [u8; 2]) -> Option<&'static CountryFormat> {
    COUNTRIES
        .binary_search_by_key(&country_code, |country| country.code)
        .ok()
        .map(|index| &COUNTRIES[index])
}

// SWIFT IBAN Registry, Release 103 (September 2026).
// Pattern notation: n = digits, a = uppercase letters, c = uppercase alphanumeric.
static COUNTRIES: &[CountryFormat] = &[
    CountryFormat::new("AD", 24, "4!n4!n12!c"),
    CountryFormat::new("AE", 23, "3!n16!n"),
    CountryFormat::new("AL", 28, "8!n16!c"),
    CountryFormat::new("AT", 20, "5!n11!n"),
    CountryFormat::new("AZ", 28, "4!a20!c"),
    CountryFormat::new("BA", 20, "3!n3!n8!n2!n"),
    CountryFormat::new("BE", 16, "3!n7!n2!n"),
    CountryFormat::new("BG", 22, "4!a4!n2!n8!c"),
    CountryFormat::new("BH", 22, "4!a14!c"),
    CountryFormat::new("BI", 27, "5!n5!n11!n2!n"),
    CountryFormat::new("BR", 29, "8!c5!n10!n1!c1!c"),
    CountryFormat::new("BY", 28, "4!c4!n16!c"),
    CountryFormat::new("CH", 21, "5!n12!c"),
    CountryFormat::new("CR", 22, "4!n14!n"),
    CountryFormat::new("CY", 28, "3!n5!n16!c"),
    CountryFormat::new("CZ", 24, "4!n16!n"),
    CountryFormat::new("DE", 22, "8!n10!n"),
    CountryFormat::new("DJ", 27, "5!n5!n11!n2!n"),
    CountryFormat::new("DK", 18, "4!n9!n1!n"),
    CountryFormat::new("DO", 28, "4!c20!n"),
    CountryFormat::new("EE", 20, "2!n14!n"),
    CountryFormat::new("EG", 29, "4!n4!n17!n"),
    CountryFormat::new("ES", 24, "4!n4!n1!n1!n10!n"),
    CountryFormat::new("FI", 18, "3!n11!n"),
    CountryFormat::new("FK", 18, "2!a12!n"),
    CountryFormat::new("FO", 18, "4!n9!n1!n"),
    CountryFormat::new("FR", 27, "5!n5!n11!c2!n"),
    CountryFormat::new("GB", 22, "4!a6!n8!n"),
    CountryFormat::new("GE", 22, "2!a16!n"),
    CountryFormat::new("GI", 23, "4!a15!c"),
    CountryFormat::new("GL", 18, "4!n9!n1!n"),
    CountryFormat::new("GR", 27, "3!n4!n16!c"),
    CountryFormat::new("GT", 28, "4!c20!c"),
    CountryFormat::new("HN", 28, "4!a20!n"),
    CountryFormat::new("HR", 21, "7!n10!n"),
    CountryFormat::new("HU", 28, "3!n4!n1!n15!n1!n"),
    CountryFormat::new("IE", 22, "4!a6!n8!n"),
    CountryFormat::new("IL", 23, "3!n3!n13!n"),
    CountryFormat::new("IQ", 23, "4!a3!n12!n"),
    CountryFormat::new("IS", 26, "4!n2!n6!n10!n"),
    CountryFormat::new("IT", 27, "1!a5!n5!n12!c"),
    CountryFormat::new("JO", 30, "4!a4!n18!c"),
    CountryFormat::new("KW", 30, "4!a22!c"),
    CountryFormat::new("KZ", 20, "3!n13!c"),
    CountryFormat::new("LB", 28, "4!n20!c"),
    CountryFormat::new("LC", 32, "4!a24!c"),
    CountryFormat::new("LI", 21, "5!n12!c"),
    CountryFormat::new("LT", 20, "5!n11!n"),
    CountryFormat::new("LU", 20, "3!n13!c"),
    CountryFormat::new("LV", 21, "4!a13!c"),
    CountryFormat::new("LY", 25, "3!n3!n15!n"),
    CountryFormat::new("MC", 27, "5!n5!n11!c2!n"),
    CountryFormat::new("MD", 24, "2!c18!c"),
    CountryFormat::new("ME", 22, "3!n13!n2!n"),
    CountryFormat::new("MK", 19, "3!n10!c2!n"),
    CountryFormat::new("MN", 20, "4!n12!n"),
    CountryFormat::new("MR", 27, "5!n5!n11!n2!n"),
    CountryFormat::new("MT", 31, "4!a5!n18!c"),
    CountryFormat::new("MU", 30, "4!a2!n2!n12!n3!n3!a"),
    CountryFormat::new("NI", 28, "4!a20!n"),
    CountryFormat::new("NL", 18, "4!a10!n"),
    CountryFormat::new("NO", 15, "4!n6!n1!n"),
    CountryFormat::new("OM", 23, "3!n16!c"),
    CountryFormat::new("PK", 24, "4!a16!c"),
    CountryFormat::new("PL", 28, "8!n16!n"),
    CountryFormat::new("PS", 29, "4!a21!c"),
    CountryFormat::new("PT", 25, "4!n4!n11!n2!n"),
    CountryFormat::new("QA", 29, "4!a21!c"),
    CountryFormat::new("RO", 24, "4!a16!c"),
    CountryFormat::new("RS", 22, "3!n13!n2!n"),
    CountryFormat::new("RU", 33, "9!n5!n15!c"),
    CountryFormat::new("SA", 24, "2!n18!c"),
    CountryFormat::new("SC", 31, "4!a2!n2!n16!n3!a"),
    CountryFormat::new("SD", 18, "2!n12!n"),
    CountryFormat::new("SE", 24, "3!n16!n1!n"),
    CountryFormat::new("SI", 19, "5!n8!n2!n"),
    CountryFormat::new("SK", 24, "4!n6!n10!n"),
    CountryFormat::new("SM", 27, "1!a5!n5!n12!c"),
    CountryFormat::new("SO", 23, "4!n3!n12!n"),
    CountryFormat::new("ST", 25, "4!n4!n11!n2!n"),
    CountryFormat::new("SV", 28, "4!a20!n"),
    CountryFormat::new("TL", 23, "3!n14!n2!n"),
    CountryFormat::new("TN", 24, "2!n3!n13!n2!n"),
    CountryFormat::new("TR", 26, "5!n1!n16!c"),
    CountryFormat::new("UA", 29, "6!n19!c"),
    CountryFormat::new("VA", 22, "3!n15!n"),
    CountryFormat::new("VG", 24, "4!a16!n"),
    CountryFormat::new("XK", 20, "4!n10!n2!n"),
    CountryFormat::new("YE", 30, "4!a4!n18!c"),
];
