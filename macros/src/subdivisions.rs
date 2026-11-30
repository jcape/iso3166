//! ISO 3166-2 subdivision records suitable for use in macros.

use heck::{ToPascalCase as _, ToTitleCase};
use iso3166_parsers::ipregistry::Subdivision;
use proc_macro2::Span;
use std::collections::BTreeMap;
use syn::{Error, Ident, LitByteStr, LitStr, Result};

/// A struct of arrays containing unique subdivision categories.
#[derive(Clone)]
pub(crate) struct Categories {
    /// The documentation string of the category.
    doc: Vec<String>,
    /// The category identifier.
    ident: Vec<Ident>,
    /// The raw string, useful as a key.
    raw: Vec<String>,
}

impl Categories {
    /// The documentation strings for each category.
    pub(crate) fn doc(&self) -> &[String] {
        &self.doc
    }

    /// The identifiers for each category.
    pub(crate) fn ident(&self) -> &[Ident] {
        &self.ident
    }

    /// The raw string value, useful as a key.
    pub(crate) fn raw(&self) -> &[String] {
        &self.raw
    }

    /// Create a subdivision categories list from the given subdivision data.
    #[expect(clippy::single_call_fn, reason = "Clean code.")]
    pub(crate) fn from_ipregistry(subdivisions: &[Subdivision]) -> Self {
        let mut raw = subdivisions
            .iter()
            .map(|sub| sub.category.as_str())
            .collect::<Vec<_>>();
        raw.sort_unstable();
        raw.dedup();
        let raw = raw.into_iter().map(ToOwned::to_owned).collect::<Vec<_>>();

        let ident = raw
            .iter()
            .map(|s| {
                let id = s.trim().to_pascal_case();
                quote::format_ident!("{id}")
            })
            .collect::<Vec<_>>();

        let doc = raw
            .iter()
            .map(|s| s.trim().to_title_case())
            .collect::<Vec<_>>();

        assert_eq!(doc.len(), ident.len());
        assert_eq!(ident.len(), raw.len());

        Self { doc, ident, raw }
    }
}

/// A struct of arrays containing the subdivisions of a single country.
#[derive(Clone)]
pub(crate) struct Subdivisions {
    /// The ISO 3166-1 alpha-2 code of the country these subdivisions belong to.
    country_code: String,
    /// The enum variant identifier for each subdivision.
    ident: Vec<Ident>,
    /// The documentation for each subdivision, in the form `code - name`.
    doc: Vec<String>,
    /// The ISO 3166-2 code of each subdivision, as a string literal.
    code_str: Vec<LitStr>,
    /// The ISO 3166-2 code of each subdivision, as a byte string literal.
    code_bytes: Vec<LitByteStr>,
    /// The ISO 3166-2 Alpha2 identifier this subdivision is for.
    country_ident: Vec<Ident>,
    /// The parent sub-division, if there is one.
    parent_ident: Vec<Option<Ident>>,
    /// The type of each subdivision entry.
    category: Vec<Ident>,
}

impl Subdivisions {
    /// Retrieve the ISO 3166-1 alpha-2 country code.
    #[expect(
        clippy::single_call_fn,
        reason = "Accessor kept alongside its siblings"
    )]
    pub(crate) fn country_code(&self) -> &str {
        &self.country_code
    }

    /// Retrieve the subdivision identifiers, as a slice.
    pub(crate) fn ident(&self) -> &[Ident] {
        &self.ident
    }

    /// Retrieve the documentation strings, as a slice.
    pub(crate) fn doc(&self) -> &[String] {
        &self.doc
    }

    /// Retrieve the ISO 3166-2 code string literals, as a slice.
    pub(crate) fn code_str(&self) -> &[LitStr] {
        &self.code_str
    }

    /// Retrieve the ISO 3166-2 code byte string literals, as a slice.
    pub(crate) fn code_bytes(&self) -> &[LitByteStr] {
        &self.code_bytes
    }

    #[expect(dead_code, reason = "Not yet used in the macro expansion")]
    /// Retrieve the parent country identifiers, as a slice.
    pub(crate) fn country_ident(&self) -> &[Ident] {
        &self.country_ident
    }

    /// Retrieve the parent subdivision identifiers, as a slice.
    pub(crate) fn parent_ident(&self) -> &[Option<Ident>] {
        &self.parent_ident
    }

    /// Retrieve the categories, as a slice.
    pub(crate) fn category(&self) -> &[Ident] {
        &self.category
    }
}

/// Examines the given ipregistry data and prepares the relevant struct-of-arrays for macro use.
///
/// Records without a subdivision code, or with a code of `-`, are silently skipped.
///
/// # Errors
///
/// - When a subdivision name cannot be converted into a valid ASCII identifier.
#[expect(
    clippy::single_call_fn,
    reason = "Specialized constructor keeping subdivision logic together"
)]
pub(crate) fn prepare_ipregistry(
    span: Span,
    records: &[Subdivision],
) -> Result<(Categories, BTreeMap<String, Subdivisions>)> {
    let mut records_by_code = BTreeMap::new();
    let mut records_by_country = Vec::new();

    let categories = Categories::from_ipregistry(records);

    // Index individual subdivisions by code and country, and grab ancestry
    for record in records {
        let code = record.code.trim();
        if code.is_empty() || code == "-" {
            continue;
        }

        let country = record.country_code.trim();
        if country.len() != 2 {
            continue;
        }

        // Only the first row of a code is used; later rows are alternate languages.
        if records_by_code.insert(code, record).is_none() {
            records_by_country.push((country, record));
        }
    }

    // Names are not unique within a country, so colliding identifiers get their code suffixed.
    let mut base_idents = BTreeMap::new();
    let mut base_counts = BTreeMap::<(&str, String), usize>::new();
    for &(country, record) in &records_by_country {
        let ident = name_to_ident(span, record.name.trim())?;
        *base_counts.entry((country, ident.to_string())).or_default() += 1;
        base_idents.insert(record.code.trim(), (country, ident));
    }
    let mut idents_by_code = BTreeMap::new();
    for (code, (country, ident)) in base_idents {
        let unique = base_counts.get(&(country, ident.to_string())).copied() == Some(1);
        let ident = if unique {
            ident
        } else {
            let suffix = code.rsplit('-').next().unwrap_or(code).to_pascal_case();
            quote::format_ident!("{ident}{suffix}")
        };
        idents_by_code.insert(code, ident);
    }

    let cat_idents_by_raw = categories
        .raw()
        .iter()
        .zip(categories.ident())
        .collect::<BTreeMap<_, _>>();

    let mut subs = BTreeMap::new();

    // Build each country's Subdivisions structure
    for (country_code, record) in records_by_country {
        let code = record.code.trim();
        let name = record.name.trim();
        let ident = idents_by_code
            .get(code)
            .cloned()
            .expect("Every code has an identifier");
        let doc = format!(" {code} - {name}");

        let entry = subs
            .entry(country_code.to_owned())
            .or_insert_with(|| Subdivisions {
                country_code: country_code.to_owned(),
                ident: Vec::new(),
                doc: Vec::new(),
                code_str: Vec::new(),
                code_bytes: Vec::new(),
                country_ident: Vec::new(),
                parent_ident: Vec::new(),
                category: Vec::new(),
            });

        entry.ident.push(ident);
        entry.doc.push(doc);
        entry.code_str.push(LitStr::new(code, Span::mixed_site()));
        entry
            .code_bytes
            .push(LitByteStr::new(code.as_bytes(), Span::mixed_site()));

        // Parent subdivision (if it exists)
        let parent = record
            .parent
            .as_deref()
            .and_then(|parent_code| idents_by_code.get(parent_code.trim()))
            .cloned();

        entry.parent_ident.push(parent);

        // Category
        let cat = cat_idents_by_raw
            .get(&record.category)
            .expect("Categories must be accounted for");
        entry.category.push((*cat).to_owned());
    }

    Ok((categories, subs))
}

/// A helper function to convert a subdivision name into an identifier suitable for enum use.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn name_to_ident(span: Span, name: &str) -> Result<Ident> {
    let ascii = name.trim().chars().fold(String::new(), |mut acc, ch| {
        match to_ascii(ch) {
            Some(replacement) => acc.push_str(replacement),
            None => acc.push(ch),
        }
        acc
    });
    let ident = ascii.to_pascal_case();

    if !ident.is_ascii() {
        let message = format!("Subdivision identifier {ident:?} from {name:?} is not ASCII");
        return Err(Error::new(span, message));
    }

    syn::parse_str::<Ident>(&ident).map_err(|error| {
        let message = format!("Invalid subdivision identifier {ident:?} from {name:?}: {error}");
        Error::new(span, message)
    })
}

/// Translate a non-ASCII character into an ASCII equivalent, if one is known.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn to_ascii(ch: char) -> Option<&'static str> {
    let retval = match ch {
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => "A",
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ạ' | 'ả' | 'ầ' | 'ậ' | 'ắ' | 'ằ'
        | 'ẵ' => "a",
        'Æ' => "AE",
        'æ' => "ae",
        'Ç' | 'Ć' | 'Ĉ' | 'Ċ' | 'Č' => "C",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'Ď' | 'Đ' | 'Ð' | 'Ḑ' => "D",
        'ď' | 'đ' | 'ð' | 'ḍ' | 'ḑ' | 'ḓ' => "d",
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => "E",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ə' | 'ǝ' | 'ế' | 'ề' | 'ệ' => {
            "e"
        }
        'Ĝ' | 'Ğ' | 'Ġ' | 'Ģ' => "G",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'Ĥ' | 'Ħ' | 'Ḥ' | 'Ḩ' => "H",
        'ĥ' | 'ħ' | 'ḥ' | 'ḩ' => "h",
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' | 'İ' => "I",
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ị' => "i",
        'Ĵ' => "J",
        'ĵ' => "j",
        'Ķ' => "K",
        'ķ' => "k",
        'Ĺ' | 'Ļ' | 'Ľ' | 'Ŀ' | 'Ł' => "L",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' | 'ḷ' => "l",
        'Ñ' | 'Ń' | 'Ņ' | 'Ň' => "N",
        'ñ' | 'ń' | 'ņ' | 'ň' | 'ṇ' | 'ṉ' => "n",
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ŏ' | 'Ő' => "O",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ơ' | 'ǒ' | 'ọ' | 'ồ' | 'ộ' | 'ớ' => {
            "o"
        }
        'Œ' => "OE",
        'œ' => "oe",
        'Ŕ' | 'Ŗ' | 'Ř' => "R",
        'ŕ' | 'ŗ' | 'ř' | 'ṟ' | 'ṙ' | 'ṛ' => "r",
        'Ś' | 'Ŝ' | 'Ş' | 'Š' | 'Ș' => "S",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
        'ß' => "ss",
        'Ţ' | 'Ť' | 'Ŧ' | 'Ț' => "T",
        'ţ' | 'ť' | 'ŧ' | 'ț' | 'ṭ' => "t",
        'Þ' => "Th",
        'þ' => "th",
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' => "U",
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ư' | 'ừ' => "u",
        'Ṃ' => "M",
        'ṃ' => "m",
        'Ŵ' => "W",
        'ŵ' => "w",
        'Ý' | 'Ÿ' | 'Ŷ' => "Y",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'Ź' | 'Ż' | 'Ž' => "Z",
        'ź' | 'ż' | 'ž' | 'ẕ' => "z",
        '‘' | '’' | 'ʻ' | 'ʼ' => "'",
        '‐' | '‑' | '–' | '—' => "-",
        // Combining diacritical marks and footnote daggers carry no letter value.
        '\u{304}' | '\u{305}' | '\u{306}' | '\u{323}' | '\u{327}' | '\u{32e}' | '\u{331}' | '†' => {
            ""
        }
        _ => return None,
    };

    Some(retval)
}

#[cfg(test)]
mod test {
    use super::prepare_ipregistry;
    use iso3166_parsers::ipregistry::Subdivision;
    use proc_macro2::Span;
    use syn::LitStr;

    /// Build an ipregistry record from the given fields.
    fn record(country_code: &str, name: &str, code: &str, parent: Option<&str>) -> Subdivision {
        Subdivision {
            country_code: country_code.to_owned(),
            code: code.to_owned(),
            name: name.to_owned(),
            language_code: "en".to_owned(),
            parent: parent.map(ToOwned::to_owned),
            category: "STATE".to_owned(),
            local_variant: None,
        }
    }

    #[test]
    fn groups_and_filters() {
        let records = [
            record("US", "New York", "US-NY", None),
            record("AQ", "Antarctica", "-", None),
            record("CA", "Ontario", "CA-ON", None),
            record("CA", "Québec", "CA-QC", None),
            record("ZZ", "Nowhere", " ", None),
            record("US", "North Carolina", "US-NC", None),
        ];

        let (_, map) =
            prepare_ipregistry(Span::call_site(), &records).expect("Could not build subdivisions");

        assert_eq!(map.len(), 2);

        let us = map.get("US").expect("Missing US");
        assert_eq!(us.country_code(), "US");
        assert_eq!(us.doc(), [" US-NY - New York", " US-NC - North Carolina"]);
        assert_eq!(us.ident(), ["NewYork", "NorthCarolina"]);
        let us_codes = us.code_str().iter().map(LitStr::value).collect::<Vec<_>>();
        assert_eq!(us_codes, ["US-NY", "US-NC"]);
        assert_eq!(us.code_bytes().len(), 2);

        let ca = map.get("CA").expect("Missing CA");
        assert_eq!(ca.ident(), ["Ontario", "Quebec"]);
        assert_eq!(ca.doc(), [" CA-ON - Ontario", " CA-QC - Québec"]);
    }

    #[test]
    fn resolves_parents() {
        let records = [
            record("GB", "England", "GB-ENG", None),
            record("GB", "Kent", "GB-KEN", Some("GB-ENG")),
        ];

        let (_, map) =
            prepare_ipregistry(Span::call_site(), &records).expect("Could not build subdivisions");
        let gb = map.get("GB").expect("Missing GB");

        assert_eq!(gb.parent_ident().len(), 2);
        assert!(gb.parent_ident()[0].is_none());
        assert_eq!(
            gb.parent_ident()[1].as_ref().expect("Missing parent"),
            "England"
        );
        assert_eq!(gb.category(), ["State", "State"]);
    }

    #[test]
    fn transliterates_names() {
        let records = [
            record("AX", "Ålands skärgård", "AX-01", None),
            record("DE", "Thüringen", "DE-TH", None),
            record("RO", "Timiș", "RO-TM", None),
        ];

        let (_, map) =
            prepare_ipregistry(Span::call_site(), &records).expect("Could not build subdivisions");

        assert_eq!(
            map.get("AX").expect("Missing AX").ident(),
            ["AlandsSkargard"]
        );
        assert_eq!(map.get("DE").expect("Missing DE").ident(), ["Thuringen"]);
        assert_eq!(map.get("RO").expect("Missing RO").ident(), ["Timis"]);
    }

    #[test]
    fn rejects_unknown_non_ascii() {
        let records = [record("JP", "東京都", "JP-13", None)];

        assert!(prepare_ipregistry(Span::call_site(), &records).is_err());
    }

    #[test]
    fn ipregistry_csv() {
        const CSV: &str = include_str!("../../parsers/src/ipregistry/subdivisions.csv");

        let records = csv::Reader::from_reader(CSV.as_bytes())
            .deserialize::<Subdivision>()
            .collect::<Result<Vec<_>, _>>()
            .expect("Could not parse CSV");

        let (_, map) =
            prepare_ipregistry(Span::call_site(), &records).expect("Could not build subdivisions");

        assert!(!map.contains_key("AQ"));
        assert_eq!(map.get("US").expect("Missing US").ident().len(), 57);
    }
}
