//! Procedural Macros for generating ISO 3166 enumerations and structures.

mod config;
mod countries;
mod subdivisions;

use crate::{
    config::{Config, Source},
    countries::Countries,
    subdivisions::{Categories, Subdivisions},
};
use core::result::Result as StdResult;
use csv::Reader;
use iso3166_parsers::ipregistry::{Country as IpregistryCountry, CountrySovereignty, Subdivision};
use proc_macro::TokenStream as TokenStream1;
use proc_macro2::{Span, TokenStream};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use syn::{Error, Ident, Meta, Result, Token, parse::Parser, punctuated::Punctuated};

/// Build the body of a `parent()` method, for either the country code or subdivision enums.
///
/// The `child` and `parent` slices are parallel: `parent[i]` is the parent variant of
/// `child[i]`, if it has one. The result is a match statement containing only those variants
/// which have a parent, with a default `None` arm.
///
/// # Panics
///
/// When the `child` and `parent` slices have different lengths.
fn parent_body(child: &[Ident], parent: &[Option<Ident>]) -> TokenStream {
    assert_eq!(
        child.len(),
        parent.len(),
        "Every child variant must have exactly one (optional) parent entry"
    );

    let (child, parent) = child
        .iter()
        .zip(parent.iter())
        .filter_map(|(child, parent)| parent.clone().map(|parent| (child.clone(), parent)))
        .unzip::<_, _, Vec<_>, Vec<_>>();

    quote::quote! {
        match self {
            #(
                Self::#child => Some(Self::#parent),
            )*
            _ => None,
        }
    }
}

/// The primary method to output the `Numeric` enum.
#[expect(clippy::single_call_fn, reason = "Clean code, separation of concerns")]
fn numeric(countries: &Countries) -> TokenStream {
    let ident = countries.ident();
    let doc = countries.doc();
    let numeric = countries.numeric();
    let parent_body = parent_body(countries.ident(), countries.parent());

    let user = Countries::user_numeric();
    let user_doc = user.doc();
    let user_ident = user.ident();
    let user_numeric = user.numeric();

    quote::quote! {
        /// ISO 3166-1 Numeric Country Codes.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        #[repr(u16)]
        pub enum Numeric {
            #(
                #[doc = #doc]
                #ident = #numeric,
            )*
            #(
                #[doc = #user_doc]
                #user_ident = #user_numeric,
            )*
        }

        impl Numeric {
            /// Try to create a new numeric value from the given 16-bit integer.
            ///
            /// # Errors
            ///
            /// - [`Error::UnknownCode`] when the code is unknown.
            pub const fn from_u16(value: u16) -> Result<Self, Error> {
                match value {
                    #(
                        #numeric => Ok(Self::#ident),
                    )*
                    #(
                        #user_numeric => Ok(Self::#user_ident),
                    )*

                    _ => Err(Error::UnknownCode),
                }
            }

            /// Try to create a new numeric code from the given alpha-2 code.
            ///
            /// Note that user-assigned alpha-2 codes do not have a direct numeric representation.
            ///
            /// # Errors
            ///
            /// - [`Error::UserAssigned`] when attempting to translate to a User-assigned
            ///   Alpha-2 code to a numeric code.
            pub const fn from_alpha2(value: Alpha2) -> Result<Self, Error> {
                match value {
                    #(
                        Alpha2::#ident => Ok(Self::#ident),
                    )*
                    _ => Err(Error::UserAssigned),
                }
            }

            /// Try to create a new numeric code from the given alpha-2 code.
            ///
            /// Note that user-assigned alpha-2 codes do not have a direct numeric representation.
            ///
            /// # Errors
            ///
            /// - [`Error::UserAssigned`] when attempting to translate to a User-assigned
            ///   Alpha-3 code to a numeric code.
            pub const fn from_alpha3(value: Alpha3) -> Result<Self, Error> {
                match value {
                    #(
                        Alpha3::#ident => Ok(Self::#ident),
                    )*
                    _ => Err(Error::UserAssigned),
                }
            }

            /// Determine whether a given enum value represents a user-assigned value.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use iso3166_static::Numeric;
            ///
            /// assert!(!Numeric::UnitedStatesOfAmerica.is_user_assigned());
            /// assert!(Numeric::User900.is_user_assigned());
            /// ```
            pub const fn is_user_assigned(&self) -> bool {
                *self as u16 >= 900 && *self as u16 <= 999
            }

            /// Get the sovereign (parent) country of this country, if one exists.
            ///
            /// Dependent territories will return the country they are dependent on, while
            /// independent countries and user-assigned codes will return `None`.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use iso3166_static::Numeric;
            ///
            /// assert_eq!(
            ///     Numeric::PuertoRico.parent(),
            ///     Some(Numeric::UnitedStatesOfAmerica)
            /// );
            /// assert_eq!(Numeric::UnitedStatesOfAmerica.parent(), None);
            /// ```
            #[inline]
            pub const fn parent(&self) -> Option<Self> {
                #parent_body
            }
        }

        impl PartialEq<Alpha2> for Numeric {
            fn eq(&self, other: &Alpha2) -> bool {
                match self {
                    #(
                        Self::#ident => *other == Alpha2::#ident,
                    )*
                    _ => false,
                }
            }
        }

        impl PartialEq<Alpha3> for Numeric {
            fn eq(&self, other: &Alpha3) -> bool {
                match self {
                    #(
                        Self::#ident => *other == Alpha3::#ident,
                    )*
                    _ => false,
                }
            }
        }
    }
}

/// The primary function to emit the `Alpha2` enum.
#[expect(clippy::too_many_lines, clippy::single_call_fn, reason = "Clean code.")]
fn alpha2(countries: &Countries) -> TokenStream {
    let ident = countries.ident();
    let doc = countries.doc();
    let alpha2_str = countries.alpha2_str();
    let alpha2_bytes = countries.alpha2_bytes();
    let parent_body = parent_body(countries.ident(), countries.parent());

    let user = Countries::user_alpha2();
    let user_doc = user.doc();
    let user_ident = user.ident();
    let user_alpha2_str = user.alpha2_str();
    let user_alpha2_bytes = user.alpha2_bytes();

    quote::quote! {
        /// ISO 3166-1 Alpha-2 Country Codes.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum Alpha2 {
            #(
                #[doc = #doc]
                #ident,
            )*

            #(
                #[doc = #user_doc]
                #user_ident,
            )*
        }

        impl Alpha2 {
            /// Parse the given alpha-2 string slice into the enum value.
            ///
            /// # Errors
            ///
            /// - [`Error::UnknownCode`] when the string value is not a valid code.
            #[inline]
            pub const fn from_str_slice(value: &str) -> Result<Self, Error> {
                if !value.is_ascii() {
                    return Err(Error::InvalidCharset);
                }

                if value.len() != 2 {
                    return Err(Error::InvalidLength);
                }

                match value.as_bytes() {
                    #(
                        #alpha2_bytes => Ok(Self::#ident),
                    )*

                    #(
                        #user_alpha2_bytes => Ok(Self::#user_ident),
                    )*

                    _ => Err(Error::UnknownCode),
                }
            }

            /// Try to convert the given numeric value into the alpha-2 value.
            ///
            /// # Errors
            ///
            /// - [`Error::UserAssigned`] when the numeric value is unassigned and cannot be
            ///   converted.
            #[inline]
            pub const fn from_numeric(value: Numeric) -> Result<Self, Error> {
                match value {
                    #(
                        Numeric::#ident => Ok(Self::#ident),
                    )*
                    _ => Err(Error::UserAssigned),
                }
            }

            /// Try to convert the given alpha-3 value into the alpha-2 value.
            ///
            /// # Errors
            ///
            /// - [`Error::UserAssigned`] when the numeric value is unassigned and cannot be
            ///   converted.
            #[inline]
            pub const fn from_alpha3(value: Alpha3) -> Result<Self, Error> {
                match value {
                    #(
                        Alpha3::#ident => Ok(Self::#ident),
                    )*
                    _ => Err(Error::UserAssigned),
                }
            }

            /// Get the string representation of the given Alpha-2 code.
            #[inline]
            pub const fn as_str(&self) -> &'static str {
                match self {
                    #(
                        Self::#ident => #alpha2_str,
                    )*

                    #(
                        Self::#user_ident => #user_alpha2_str,
                    )*
                }
            }

            /// Determine whether a given enum value represents a user-assigned value.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use iso3166_static::Alpha2;
            ///
            /// assert!(!Alpha2::UnitedStatesOfAmerica.is_user_assigned());
            /// assert!(Alpha2::UserXX.is_user_assigned());
            /// ```
            #[inline]
            pub const fn is_user_assigned(&self) -> bool {
                match self {
                    #(
                        Self::#user_ident => true,
                    )*

                    _ => false,
                }
            }

            /// Get the sovereign (parent) country of this country, if one exists.
            ///
            /// Dependent territories will return the country they are dependent on, while
            /// independent countries and user-assigned codes will return `None`.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use iso3166_static::Alpha2;
            ///
            /// assert_eq!(
            ///     Alpha2::PuertoRico.parent(),
            ///     Some(Alpha2::UnitedStatesOfAmerica)
            /// );
            /// assert_eq!(Alpha2::UnitedStatesOfAmerica.parent(), None);
            /// ```
            #[inline]
            pub const fn parent(&self) -> Option<Self> {
                #parent_body
            }
        }

        impl PartialEq<Numeric> for Alpha2 {
            #[inline]
            fn eq(&self, other: &Numeric) -> bool {
                match self {
                    #(
                        Self::#ident => *other == Numeric::#ident,
                    )*
                    _ => false,
                }
            }
        }

        impl PartialEq<Alpha3> for Alpha2 {
            #[inline]
            fn eq(&self, other: &Alpha3) -> bool {
                match self {
                    #(
                        Self::#ident => *other == Alpha3::#ident,
                    )*
                    _ => false,
                }
            }
        }
    }
}

/// The primary method to generate the `Alpha3` enum.
#[expect(clippy::too_many_lines, clippy::single_call_fn, reason = "Clean code.")]
fn alpha3(countries: &Countries) -> TokenStream {
    let doc = countries.doc();
    let ident = countries.ident();
    let alpha3_str = countries.alpha3_str();
    let alpha3_bytes = countries.alpha3_bytes();
    let parent_body = parent_body(countries.ident(), countries.parent());

    let user = Countries::user_alpha3();
    let user_doc = user.doc();
    let user_ident = user.ident();
    let user_alpha3_str = user.alpha3_str();
    let user_alpha3_bytes = user.alpha3_bytes();

    quote::quote! {
        /// ISO 3166-1 Alpha-3 Country Codes.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum Alpha3 {
            #(
                #[doc = #doc]
                #ident,
            )*
            #(
                #[doc = #user_doc]
                #user_ident,
            )*
        }

        impl Alpha3 {
            /// Parse the given alpha-3 string slice into the enum value.
            ///
            /// # Errors
            ///
            /// - [`Error::UnknownCode`] when the string value is not a valid alpha-3 code.
            #[inline]
            pub const fn from_str_slice(value: &str) -> Result<Self, Error> {
                if !value.is_ascii() {
                    return Err(Error::InvalidCharset);
                }

                if value.len() != 3 {
                    return Err(Error::InvalidLength);
                }

                match value.as_bytes() {
                    #(
                        #alpha3_bytes => Ok(Self::#ident),
                    )*

                    #(
                        #user_alpha3_bytes => Ok(Self::#user_ident),
                    )*

                    _ => Err(Error::UnknownCode),
                }
            }

            /// Try to convert the given numeric value into the alpha-3 value.
            ///
            /// # Errors
            ///
            /// - [`Error::UserAssigned`] when the numeric value is unassigned and cannot be
            ///   converted.
            #[inline]
            pub const fn from_numeric(value: Numeric) -> Result<Self, Error> {
                match value {
                    #(
                        Numeric::#ident => Ok(Self::#ident),
                    )*
                    _ => Err(Error::UserAssigned),
                }
            }

            /// Try to convert the given alpha-2 value into the alpha-3 value.
            ///
            /// # Errors
            ///
            /// - [`Error::UserAssigned`] when the numeric value is unassigned and cannot be
            ///   converted.
            #[inline]
            pub const fn from_alpha2(value: Alpha2) -> Result<Self, Error> {
                match value {
                    #(
                        Alpha2::#ident => Ok(Self::#ident),
                    )*
                    _ => Err(Error::UserAssigned),
                }
            }

            /// Get the string representation of the given Alpha-3 code.
            #[inline]
            pub const fn as_str(&self) -> &'static str {
                match self {
                    #(
                        Self::#ident => #alpha3_str,
                    )*

                    #(
                        Self::#user_ident => #user_alpha3_str,
                    )*
                }
            }

            /// Determine whether a given enum value represents a user-assigned value.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use iso3166_static::Alpha3;
            ///
            /// assert!(!Alpha3::UnitedStatesOfAmerica.is_user_assigned());
            /// assert!(Alpha3::UserZZZ.is_user_assigned());
            /// ```
            #[inline]
            pub const fn is_user_assigned(&self) -> bool {
                match self {
                    #(
                        Self::#user_ident => true,
                    )*

                    _ => false,
                }
            }

            /// Get the sovereign (parent) country of this country, if one exists.
            ///
            /// Dependent territories will return the country they are dependent on, while
            /// independent countries and user-assigned codes will return `None`.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use iso3166_static::Alpha3;
            ///
            /// assert_eq!(
            ///     Alpha3::PuertoRico.parent(),
            ///     Some(Alpha3::UnitedStatesOfAmerica)
            /// );
            /// assert_eq!(Alpha3::UnitedStatesOfAmerica.parent(), None);
            /// ```
            #[inline]
            pub const fn parent(&self) -> Option<Self> {
                #parent_body
            }
        }

        impl PartialEq<Numeric> for Alpha3 {
            #[inline]
            fn eq(&self, other: &Numeric) -> bool {
                match self {
                    #(
                        Self::#ident => *other == Numeric::#ident,
                    )*
                    _ => false,
                }
            }
        }

        impl PartialEq<Alpha2> for Alpha3 {
            #[inline]
            fn eq(&self, other: &Alpha2) -> bool {
                match self {
                    #(
                        Self::#ident => *other == Alpha2::#ident,
                    )*
                    _ => false,
                }
            }
        }
    }
}

/// Generate the ISO 3166-2 subdivision enum for a single country.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn subdivision_enum(ident: &Ident, country_doc: &str, subdivisions: &Subdivisions) -> TokenStream {
    let enum_doc = format!(" ISO 3166-2 Subdivisions of {}.", country_doc.trim());
    let doc = subdivisions.doc();
    let variant = subdivisions.ident();
    let code_str = subdivisions.code_str();
    let code_bytes = subdivisions.code_bytes();
    let category = subdivisions.category();
    let parent_body = parent_body(variant, subdivisions.parent_ident());

    quote::quote! {
        #[doc = #enum_doc]
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum #ident {
            #(
                #[doc = #doc]
                #variant,
            )*
        }

        impl #ident {
            /// Retrieve the ISO 3166-1 numeric country code which these subdivisions are for.
            pub const fn numeric() -> Numeric {
                Numeric::#ident
            }

            /// Retrieve the ISO 3166-1 alpha-2 country code which these subdivisions are for.
            pub const fn alpha2() -> Alpha2 {
                Alpha2::#ident
            }

            /// Retrieve the ISO 3166-1 alpha-2 country which these subdivisions are for.
            pub const fn alpha3() -> Alpha3 {
                Alpha3::#ident
            }

            /// Parse the given ISO 3166-2 code string slice into the enum value.
            ///
            /// # Errors
            ///
            /// - [`Error::UnknownCode`] when the string value is not a known subdivision code
            ///   for this country.
            #[inline]
            pub const fn from_static_str(value: &str) -> Result<Self, Error> {
                match value.as_bytes() {
                    #(
                        #code_bytes => Ok(Self::#variant),
                    )*
                    _ => Err(Error::UnknownCode),
                }
            }

            /// Get the ISO 3166-2 code of the given subdivision.
            #[inline]
            pub const fn as_str(&self) -> &'static str {
                match self {
                    #(
                        Self::#variant => #code_str,
                    )*
                }
            }
        }

        impl Subdivision for #ident {
            const NUMERIC: Numeric = Numeric::#ident;
            const ALPHA2: Alpha2 = Alpha2::#ident;
            const ALPHA3: Alpha3 = Alpha3::#ident;

            #[inline]
            fn parent(&self) -> Option<Self> {
                #parent_body
            }

            #[inline]
            fn category(&self) -> Category {
                match self {
                    #(
                        Self::#variant => Category::#category,
                    )*
                    _ => panic!("Variant not accounted for, invalid code generation"),
                }
            }
        }

        impl From<#ident> for Location {
            #[inline]
            fn from(value: #ident) -> Location {
                Location::#ident(value)
            }
        }
    }
}

/// Generate the `Location` enum, which pairs each country with its (optional) subdivision.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn location(variants: &[TokenStream]) -> TokenStream {
    quote::quote! {
        /// A location, consisting of a country and, where the country has ISO 3166-2
        /// subdivisions, a subdivision within it.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum Location {
            #(
                #variants
            )*
        }
    }
}

/// Generate a category enum.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn categories(categories: &Categories) -> TokenStream {
    let doc = categories.doc();
    let ident = categories.ident();
    let raw = categories.raw();

    quote::quote! {
        #[derive(Clone, Copy, Eq, Debug, Hash, Ord, PartialEq, PartialOrd)]
        #[cfg_attr(feature = "serde", derive(::serde::Serialize, ::serde::Deserialize))]
        #[non_exhaustive]
        /// The category of an ISO 3166-2 subdivision.
        pub enum Category {
            #(
                #[doc = #doc]
                #[cfg_attr(feature = "serde", serde(rename = #raw))]
                #ident,
            )*
        }

        impl ::core::fmt::Display for Category {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                let s = match self {
                    #(
                        Self::#ident => #raw,
                    )*
                    _ => "UNKNOWN",
                };

                f.write_str(s)
            }
        }
    }
}

/// Generate the per-country subdivision enums, inside a `subdivisions` module, and the
/// `Location` enum.
///
/// # Errors
///
/// - When a country code in the subdivisions map is not present in the given countries.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn subdivisions(
    countries: &Countries,
    cats: &Categories,
    subdivisions: &BTreeMap<String, Subdivisions>,
) -> Result<TokenStream> {
    let mut enums = TokenStream::new();
    let mut location_variants = Vec::with_capacity(countries.ident().len());
    let mut seen = 0usize;

    let categories = categories(cats);

    for ((ident, doc), alpha2) in countries
        .ident()
        .iter()
        .zip(countries.doc())
        .zip(countries.alpha2_str())
    {
        if let Some(subdivisions) = subdivisions.get(&alpha2.value()) {
            seen = seen.saturating_add(1);
            enums.extend(subdivision_enum(ident, doc, subdivisions));

            location_variants.push(quote::quote! {
                #[doc = #doc]
                #ident(subdivisions::#ident),
            });
        } else {
            location_variants.push(quote::quote! {
                #[doc = #doc]
                #ident,
            });
        }
    }

    if seen != subdivisions.len() {
        let known = countries
            .alpha2_str()
            .iter()
            .map(syn::LitStr::value)
            .collect::<Vec<_>>();
        let unknown = subdivisions
            .values()
            .map(Subdivisions::country_code)
            .filter(|code| !known.iter().any(|known| known == code))
            .collect::<Vec<_>>();
        let message = format!("Subdivisions found for unknown country codes: {unknown:?}");

        return Err(Error::new(Span::call_site(), message));
    }

    let mut retval = quote::quote! {
        /// ISO 3166-2 subdivision enums, one per country with subdivisions.
        pub mod subdivisions {
            use super::{Alpha2, Alpha3, Error, Location, Numeric};

            /// A trait common to all subdivision enums.
            pub trait Subdivision {
                /// The ISO 3166-1 numeric country code which these subdivisions belong to.
                const NUMERIC: Numeric;
                /// The ISO 3166-1 alpha-2 country code which these subdivisions belong to.
                const ALPHA2: Alpha2;
                /// The ISO 3166-1 alpha-3 country code which these subdivisions belong to.
                const ALPHA3: Alpha3;

                /// Get the parent subdivision, if one exists.
                ///
                /// Some countries have nested subdivisions in the ISO 3166-2 dataset. There may be a
                /// `REGION` subdivision that is further sub-divided into several `PROVINCE`s.
                ///
                /// The `PROVINCE`s, in that case, will have their parent `REGION`.
                fn parent(&self) -> Option<Self> where Self: Sized;

                /// Get the category of a particular subdivision variant.
                fn category(&self) -> Category;
            }

            #categories

            #enums
        }
    };

    retval.extend(location(&location_variants));

    Ok(retval)
}

/// Read and deserialize every record of the given CSV file.
///
/// # Errors
///
/// - When the file cannot be opened, or a record cannot be deserialized.
fn read_csv<T: DeserializeOwned>(source: &Source) -> Result<Vec<T>> {
    Reader::from_path(source.path())
        .and_then(|mut reader| reader.deserialize::<T>().collect::<StdResult<Vec<_>, _>>())
        .map_err(|error| {
            let message = format!("Could not parse CSV path: {error}");
            Error::new(source.span(), message)
        })
}

/// The top-level fallible generation function.
#[expect(
    clippy::single_call_fn,
    reason = "Separating fallible from infallible functions"
)]
fn try_generate(tokens: TokenStream) -> Result<TokenStream> {
    let config = Punctuated::<Meta, Token![,]>::parse_terminated
        .parse2(tokens)
        .and_then(|args| Config::build(&args))?;

    let mut countries_data = read_csv::<IpregistryCountry>(config.ipregistry_countries())?;
    let sovereignty_data = read_csv::<CountrySovereignty>(config.ipregistry_sovereignty())?;
    countries_data.sort_unstable_by_key(|country| country.numeric_code);

    let countries = Countries::from_ipregistry(
        &countries_data,
        &sovereignty_data,
        config.ipregistry_countries().span(),
    )?;

    let subdivision_data = read_csv::<Subdivision>(config.ipregistry_subdivisions())?;
    let (categories, subdivision_map) =
        subdivisions::prepare_ipregistry(Span::mixed_site(), &subdivision_data)?;

    let mut retval = quote::quote! {
        /// An enumeration of errors related to ISO 3166 codes.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialOrd, PartialEq)]
        pub enum Error {
            /// The given value is not a known ISO 3166-1 code.
            UnknownCode,
            /// User-assigned codes cannot be converted between types.
            UserAssigned,
            /// The string length is not a viable code.
            InvalidLength,
            /// The string contains non-ascii characters.
            InvalidCharset,
        }
    };

    let numeric = numeric(&countries);
    retval.extend(numeric);

    let alpha2 = alpha2(&countries);
    retval.extend(alpha2);

    let alpha3 = alpha3(&countries);
    retval.extend(alpha3);

    let subdivisions = subdivisions(&countries, &categories, &subdivision_map)?;
    retval.extend(subdivisions);

    Ok(retval)
}

/// Generate the relevant types from the provided source data.
///
/// # Panics
///
/// When the generator encountered an error parsing the given input files.
#[expect(clippy::single_call_fn, reason = "Proc macro.")]
#[proc_macro]
pub fn generate(input: TokenStream1) -> TokenStream1 {
    try_generate(input.into())
        .expect("Could not generate output")
        .into()
}
