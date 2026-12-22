//! Car parks serving European airports, with their distance, services and public prices for
//! 3, 7 and 14-day stays: the [Park & Keep airport parking index][index], embedded in the crate.
//! No network access, no dependency.
//!
//! ```
//! use airport_parking_index::{airport, operators, price_stats, Stay};
//!
//! let geneva = airport("gva").expect("Geneva is in the index");
//! assert_eq!(geneva.parkings, operators("GVA").len());
//!
//! for car_park in operators("GVA").iter().take(3) {
//!     println!("{} {:?} km", car_park.name, car_park.distance_km);
//! }
//!
//! for s in price_stats("GVA") {
//!     println!("{} days: {} to {} {}, median {} ({} prices)",
//!         s.stay.days(), s.min, s.max, s.currency, s.median, s.n);
//! }
//! let week = price_stats("GVA").into_iter().find(|s| s.stay == Stay::D7).unwrap();
//! assert_eq!(week.currency, "CHF");
//! assert!(week.min <= week.median && week.median <= week.max);
//! ```
//!
//! # Limits
//!
//! Prices of edition 2026-10 were read on 11 and 12 October 2026 on the operators' own websites.
//! They are public list prices at that date, not quotes, and only part of the car parks have one:
//! a price that is `None` was not collected, it is never free. [`price_stats`] returns an
//! aggregate only from [`MIN_PRICES`] prices in the same currency, and never mixes or converts
//! currencies. How the data is collected: [method].
//!
//! The code is under the MIT licence, the data under CC BY 4.0: credit "Park & Keep" with a link
//! to the [index page][index].
//!
//! [index]: https://parkandkeep.com/en/data/airport-parking-index
//! [method]: https://parkandkeep.com/en/airport-parking/how-we-rank
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Generation time of the embedded edition (RFC 3339).
pub const GENERATED_AT: &str = "2026-10-12T16:57:17.894Z";

/// Minimum number of prices, in one currency, for an aggregate to be computed.
pub const MIN_PRICES: usize = 3;

/// A stay length priced by the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stay {
    /// 3 days.
    D3,
    /// 7 days.
    D7,
    /// 14 days.
    D14,
}

impl Stay {
    /// The stay lengths, shortest first.
    pub const ALL: [Stay; 3] = [Stay::D3, Stay::D7, Stay::D14];

    /// Number of days.
    pub fn days(self) -> u32 {
        match self {
            Stay::D3 => 3,
            Stay::D7 => 7,
            Stay::D14 => 14,
        }
    }
}

/// An airport of the index.
#[derive(Debug, Clone, PartialEq)]
pub struct Airport {
    /// IATA code.
    pub iata: String,
    /// Airport name as shown on Park & Keep.
    pub city: String,
    /// ISO 3166-1 alpha-2 country code.
    pub country: String,
    /// Section of the index (`AIRPORT`).
    pub vertical: String,
    /// Number of car parks listed.
    pub parkings: usize,
    /// Number of those car parks with at least one price.
    pub prices_collected: usize,
}

/// Services of a car park; `None` means not stated by the operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Attributes {
    pub shuttle: Option<bool>,
    pub valet: Option<bool>,
    pub covered: Option<bool>,
    pub open_24h: Option<bool>,
    pub keys_kept: Option<bool>,
    pub ev_charging: Option<bool>,
    pub online_booking: Option<bool>,
    pub online_payment: Option<bool>,
}

/// Public prices of a car park; `None` means not collected, never free.
#[derive(Debug, Clone, PartialEq)]
pub struct Price {
    /// Price of a 3-day stay.
    pub d3: Option<f64>,
    /// Price of a 7-day stay.
    pub d7: Option<f64>,
    /// Price of a 14-day stay.
    pub d14: Option<f64>,
    /// ISO 4217 currency of the three amounts.
    pub currency: Option<String>,
    /// Page of the operator where the prices were read.
    pub source_url: Option<String>,
    /// Date the page was read.
    pub checked_at: Option<String>,
    /// Start of the simulated stay, for prices read in a booking engine.
    pub stay_start: Option<String>,
    /// How the prices were read; `-` when the page had no usable price.
    pub method: Option<String>,
}

impl Price {
    /// The price of a stay length, if collected.
    pub fn amount(&self, stay: Stay) -> Option<f64> {
        match stay {
            Stay::D3 => self.d3,
            Stay::D7 => self.d7,
            Stay::D14 => self.d14,
        }
    }
}

/// A car park serving an airport.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    /// Stable identifier.
    pub id: String,
    /// IATA code of the airport served.
    pub airport: String,
    /// Name of the operator or car park.
    pub name: String,
    /// Town of the car park.
    pub city: Option<String>,
    /// Postcode of the car park.
    pub postal_code: Option<String>,
    /// Latitude (WGS 84).
    pub lat: Option<f64>,
    /// Longitude (WGS 84).
    pub lng: Option<f64>,
    /// Distance to the airport in kilometres.
    pub distance_km: Option<f64>,
    /// Services.
    pub attributes: Attributes,
    /// Website of the operator.
    pub website: Option<String>,
    /// Date the name, location and services were last checked (YYYY-MM-DD).
    pub last_verified: String,
    /// Public prices.
    pub price: Price,
}

/// Minimum, median and maximum price of one stay length at one airport, in one currency.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceStat {
    /// Stay length.
    pub stay: Stay,
    /// ISO 4217 currency.
    pub currency: String,
    /// Lowest price.
    pub min: f64,
    /// Median price, rounded to 2 decimals.
    pub median: f64,
    /// Highest price.
    pub max: f64,
    /// Number of prices.
    pub n: usize,
    /// First date the prices were read (YYYY-MM-DD).
    pub first_checked: Option<String>,
    /// Last date the prices were read (YYYY-MM-DD).
    pub last_checked: Option<String>,
}

/// The airports, in file order.
pub fn airports() -> &'static [Airport] {
    &index().airports
}

/// The airport with the given IATA code, ignoring case and surrounding spaces.
pub fn airport(iata: &str) -> Option<&'static Airport> {
    let code = normalize(iata);
    airports().iter().find(|a| a.iata == code)
}

/// Every car park, in file order.
pub fn listings() -> &'static [Listing] {
    &index().listings
}

/// The car parks serving an airport, nearest first; those without a known distance come last,
/// then by name. Empty when the code is unknown.
pub fn operators(iata: &str) -> Vec<&'static Listing> {
    let code = normalize(iata);
    let mut out: Vec<_> = listings().iter().filter(|l| l.airport == code).collect();
    out.sort_by(|a, b| {
        match (a.distance_km, b.distance_km) {
            (Some(x), Some(y)) => x.total_cmp(&y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        }
        .then_with(|| a.name.cmp(&b.name))
    });
    out
}

/// One [`PriceStat`] per stay length and currency that has at least [`MIN_PRICES`] prices at the
/// airport, by stay length then currency. An empty result means "not enough prices".
pub fn price_stats(iata: &str) -> Vec<PriceStat> {
    aggregate(&operators(iata))
}

/// The embedded data as published: CSV, UTF-8, starting with a byte order mark.
pub fn csv() -> &'static str {
    include_str!("../data/airport-parking-index.csv")
}

fn aggregate(listings: &[&Listing]) -> Vec<PriceStat> {
    // Prices and reading dates by stay length and currency.
    #[allow(clippy::type_complexity)]
    let mut groups: BTreeMap<(Stay, &str), (Vec<f64>, Vec<&str>)> = BTreeMap::new();
    for l in listings {
        let Some(currency) = l.price.currency.as_deref() else { continue };
        for stay in Stay::ALL {
            if let Some(amount) = l.price.amount(stay) {
                let group = groups.entry((stay, currency)).or_default();
                group.0.push(amount);
                group.1.extend(l.price.checked_at.as_deref().map(|d| d.get(..10).unwrap_or(d)));
            }
        }
    }
    groups
        .into_iter()
        .filter(|(_, (prices, _))| prices.len() >= MIN_PRICES)
        .map(|((stay, currency), (mut prices, dates))| {
            prices.sort_by(f64::total_cmp);
            let n = prices.len();
            let median = if n % 2 == 1 { prices[n / 2] } else { (prices[n / 2 - 1] + prices[n / 2]) / 2.0 };
            PriceStat {
                stay,
                currency: currency.to_owned(),
                min: round2(prices[0]),
                median: round2(median),
                max: round2(prices[n - 1]),
                n,
                first_checked: dates.iter().min().map(|d| d.to_string()),
                last_checked: dates.iter().max().map(|d| d.to_string()),
            }
        })
        .collect()
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn normalize(iata: &str) -> String {
    iata.trim().to_uppercase()
}

struct Index {
    airports: Vec<Airport>,
    listings: Vec<Listing>,
}

fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| load(csv()).unwrap_or_else(|e| panic!("airport-parking-index: embedded data is invalid: {e}")))
}

const HEADER: &str = "id,airport_iata,airport_city,airport_country,airport_vertical,name,city,postal_code,lat,lng,\
distance_km,shuttle,valet,covered,open_24h,keys_kept,ev_charging,online_booking,online_payment,website,last_verified,\
price_d3,price_d7,price_d14,price_currency,price_source_url,price_checked_at,price_stay_start,price_method";

fn load(text: &str) -> Result<Index, String> {
    let rows = parse_csv(text.trim_start_matches('\u{feff}'))?;
    if rows.first().map(|h| h.join(",")).as_deref() != Some(HEADER) {
        return Err("unexpected header".into());
    }
    let mut out = Index { airports: Vec::new(), listings: Vec::with_capacity(rows.len() - 1) };
    for (i, r) in rows.iter().enumerate().skip(1) {
        let listing = parse(r).map_err(|e| format!("record {}: {e}", i + 1))?;
        let p = &listing.price;
        let priced = usize::from(p.d3.is_some() || p.d7.is_some() || p.d14.is_some());
        match out.airports.iter_mut().find(|a| a.iata == r[1]) {
            Some(a) => {
                a.parkings += 1;
                a.prices_collected += priced;
            }
            None => out.airports.push(Airport {
                iata: r[1].clone(),
                city: r[2].clone(),
                country: r[3].clone(),
                vertical: r[4].clone(),
                parkings: 1,
                prices_collected: priced,
            }),
        }
        out.listings.push(listing);
    }
    Ok(out)
}

fn parse(r: &[String]) -> Result<Listing, String> {
    if r.len() != 29 {
        return Err(format!("{} fields, want 29", r.len()));
    }
    let text = |i: usize| (!r[i].is_empty()).then(|| r[i].clone());
    let number = |i: usize| match r[i].as_str() {
        "" => Ok(None),
        s => s.parse::<f64>().map(Some).map_err(|_| format!("not a number: {s:?}")),
    };
    let flag = |i: usize| match r[i].as_str() {
        "" => Ok(None),
        "true" => Ok(Some(true)),
        "false" => Ok(Some(false)),
        s => Err(format!("not a boolean: {s:?}")),
    };
    Ok(Listing {
        id: r[0].clone(),
        airport: r[1].clone(),
        name: r[5].clone(),
        city: text(6),
        postal_code: text(7),
        lat: number(8)?,
        lng: number(9)?,
        distance_km: number(10)?,
        attributes: Attributes {
            shuttle: flag(11)?,
            valet: flag(12)?,
            covered: flag(13)?,
            open_24h: flag(14)?,
            keys_kept: flag(15)?,
            ev_charging: flag(16)?,
            online_booking: flag(17)?,
            online_payment: flag(18)?,
        },
        website: text(19),
        last_verified: r[20].clone(),
        price: Price {
            d3: number(21)?,
            d7: number(22)?,
            d14: number(23)?,
            currency: text(24),
            source_url: text(25),
            checked_at: text(26),
            stay_start: text(27),
            method: text(28),
        },
    })
}

/// RFC 4180 records: quoted fields with `""` for a quote, LF or CRLF line ends, blank lines skipped.
fn parse_csv(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted => {
                if chars.next_if_eq(&'"').is_some() {
                    field.push('"');
                } else {
                    quoted = false;
                }
            }
            _ if quoted => field.push(c),
            '"' if field.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' if row.is_empty() && field.is_empty() => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(c),
        }
    }
    if quoted {
        return Err("unterminated quoted field".into());
    }
    if !row.is_empty() || !field.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

/// The examples of README.md run with the documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quotes_line_ends_and_byte_order_mark() {
        let rows = parse_csv("a,\"b, \"\"c\"\"\",\r\n\nd,\"e\nf\",g").unwrap();
        assert_eq!(rows, [vec!["a", "b, \"c\"", ""], vec!["d", "e\nf", "g"]]);
        assert!(parse_csv("a,\"b").is_err());
        assert!(csv().starts_with('\u{feff}'));
    }

    #[test]
    fn no_aggregate_below_three_prices_or_across_currencies() {
        let mut ls: Vec<Listing> = listings()[..5].to_vec();
        for (i, l) in ls.iter_mut().enumerate() {
            l.price.currency = Some(if i < 2 { "CHF" } else { "EUR" }.into());
            l.price.d3 = Some(10.0 + i as f64);
            l.price.d7 = (i != 4).then_some(20.0);
            l.price.d14 = None;
        }
        let stats = aggregate(&ls.iter().collect::<Vec<_>>());
        // 2 CHF and 3 EUR prices for 3 days, 2 and 2 for 7 days, none for 14.
        assert_eq!(stats.len(), 1);
        let s = &stats[0];
        assert_eq!((s.stay, s.currency.as_str(), s.min, s.median, s.max, s.n), (Stay::D3, "EUR", 12.0, 13.0, 14.0, 3));
    }
}
