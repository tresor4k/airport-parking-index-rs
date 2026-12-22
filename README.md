# airport-parking-index

Rust crate that embeds the [Park & Keep airport parking index](https://parkandkeep.com/en/data/airport-parking-index):
521 car parks serving 46 airports in 8 European countries, with their distance and services (shuttle, valet, covered,
open 24 hours, keys kept, EV charging, online booking and payment). For 75 of them, at 13 airports, it also has the
public price of a 3, 7 or 14-day stay, read on the operator's own website.

The data is compiled in: no network request at run time, no dependency (`serde_json` is used by the tests only).

## Install

```sh
cargo add airport-parking-index
```

## Example

```rust
use airport_parking_index::{operators, price_stats};

fn main() {
    for car_park in operators("GVA").iter().take(3) {
        println!("{}, {:?} km", car_park.name, car_park.distance_km);
    }
    for s in price_stats("GVA") {
        println!("{} days: {} to {} {}, median {} ({} prices)", s.stay.days(), s.min, s.max, s.currency, s.median, s.n);
    }
}
```

Output with edition 2026-10:

```text
Easy-Park, Some(0.9) km
Genève Aéroport P26, Some(0.9) km
Genève Aéroport P51, Some(0.9) km
3 days: 30 to 115 CHF, median 62 (5 prices)
7 days: 70 to 195 CHF, median 108.1 (5 prices)
14 days: 140 to 335 CHF, median 180 (5 prices)
```

## Functions

| Call | Returns |
|---|---|
| `airports()` | every airport, with its number of car parks and how many have a price |
| `airport(iata)` | one airport, or `None` |
| `listings()` | every car park |
| `operators(iata)` | the car parks of an airport, nearest first |
| `price_stats(iata)` | one record per stay length and currency with at least 3 prices: minimum, median, maximum, number of prices, dates read |
| `csv()` | the embedded data, as CSV |
| `GENERATED_AT` | generation time of the embedded edition |

Codes are IATA codes, matched without regard to case or surrounding spaces. A value the operator does not state is `None`.

## What the figures are, and are not

- Prices were read on 11 and 12 October 2026. They are public list prices at that date: they move with season, demand
  and promotions. They are not quotes and no operator is bound by them.
- It is a sample. 75 of the 521 car parks have a price; for the others a missing price means "not collected", never free.
- Minimum, median and maximum are given only from 3 prices in the same currency, for the same airport and stay length.
  Currencies are never mixed or converted: Geneva has 5 car parks priced in CHF and 2 in EUR, so only CHF gets an aggregate.
- How car parks are listed and prices read: [method](https://parkandkeep.com/en/airport-parking/how-we-rank). The same
  car parks can be browsed by airport, for example [Geneva](https://parkandkeep.com/en/airport-parking/geneva).

## Tests

`cargo test` compares every car park, airport, sort order and aggregate with
[vectors.json](https://github.com/tresor4k/airport-parking-index-rs/blob/main/tests/vectors.json), written by the Go module
[airport-parking-index-go](https://github.com/tresor4k/airport-parking-index-go), of which this is a port.
`python sync_data.py` copies a new edition of the [dataset](https://github.com/tresor4k/airport-parking-index).

## Licence

Code: MIT ([LICENSE](LICENSE)). Data: CC BY 4.0 ([data/LICENSE](data/LICENSE)), credit "Park & Keep" with a link to the
index page given at the top of this file.
