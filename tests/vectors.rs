//! vectors.json is written by the Go module github.com/tresor4k/airport-parking-index-go.
//! The tests compare the whole index to it; no value is typed by hand.

use airport_parking_index::*;
use serde_json::{json, Value};

fn vectors() -> Value {
    serde_json::from_str(include_str!("vectors.json")).unwrap()
}

fn num(x: Option<f64>) -> Value {
    json!(x)
}

/// Compares two JSON numbers by value (30 and 30.0 are the same price).
fn same(got: &Value, want: &Value, what: &str) {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => assert_eq!(a.as_f64(), b.as_f64(), "{what}"),
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>(), "{what}");
            a.iter().for_each(|(k, v)| same(v, &b[k], &format!("{what}.{k}")));
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{what} length");
            a.iter().zip(b).enumerate().for_each(|(i, (x, y))| same(x, y, &format!("{what}[{i}]")));
        }
        _ => assert_eq!(got, want, "{what}"),
    }
}

#[test]
fn counts_and_airports() {
    let v = vectors();
    assert_eq!(v["generated_at"], GENERATED_AT);
    assert_eq!(v["count"], listings().len());
    assert_eq!(v["min_prices"], MIN_PRICES);
    let got: Vec<Value> = airports()
        .iter()
        .map(|a| {
            json!({"iata": a.iata, "city": a.city, "country": a.country, "vertical": a.vertical,
                   "parkings": a.parkings, "prices_collected": a.prices_collected})
        })
        .collect();
    same(&json!(got), &v["airports"], "airports");
}

#[test]
fn every_car_park() {
    let v = vectors();
    let got: Vec<Value> = listings()
        .iter()
        .map(|l| {
            let (a, p, t) = (airport(&l.airport).unwrap(), &l.price, &l.attributes);
            json!({
                "id": l.id,
                "airport": {"iata": a.iata, "city": a.city, "country": a.country, "vertical": a.vertical},
                "name": l.name, "city": l.city, "postal_code": l.postal_code,
                "lat": num(l.lat), "lng": num(l.lng), "distance_km": num(l.distance_km),
                "attributes": {"shuttle": t.shuttle, "valet": t.valet, "covered": t.covered, "open_24h": t.open_24h,
                    "keys_kept": t.keys_kept, "ev_charging": t.ev_charging, "online_booking": t.online_booking,
                    "online_payment": t.online_payment},
                "website": l.website, "last_verified": l.last_verified,
                "price": {"d3": num(p.d3), "d7": num(p.d7), "d14": num(p.d14), "currency": p.currency,
                    "source_url": p.source_url, "checked_at": p.checked_at, "stay_start": p.stay_start, "method": p.method},
            })
        })
        .collect();
    same(&json!(got), &v["listings"], "listings");
}

#[test]
fn queries() {
    let v = vectors();
    let queries = v["queries"].as_array().unwrap();
    assert!(queries.len() >= 25);
    let mut below = 0;
    for q in queries {
        let code = q["query"].as_str().unwrap();
        assert_eq!(json!(airport(code).map(|a| &a.iata)), q["iata"], "{code:?}");
        let ids: Vec<_> = operators(code).iter().map(|l| &l.id).collect();
        assert_eq!(json!(ids), q["operators"], "{code:?} operators");
        let stats = price_stats(code);
        let got: Vec<Value> = stats
            .iter()
            .map(|s| {
                json!({"duration": format!("d{}", s.stay.days()), "currency": s.currency, "min": s.min, "median": s.median,
                       "max": s.max, "n": s.n, "first_checked": s.first_checked, "last_checked": s.last_checked})
            })
            .collect();
        same(&json!(got), &q["stats"], &format!("{code:?} stats"));
        for g in q["below_minimum"].as_array().unwrap() {
            below += 1;
            assert!(!stats.iter().any(|s| g["currency"] == s.currency && g["duration"] == format!("d{}", s.stay.days())));
        }
    }
    assert!(below > 0, "no group below the minimum in the vectors");
}
