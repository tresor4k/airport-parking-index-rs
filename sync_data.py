"""Copy the Park & Keep airport parking index into data/airport-parking-index.csv.

Usage: python sync_data.py [index.csv [vectors.json]]
Defaults: the latest file of ../airport-parking-index/data (https://github.com/tresor4k/airport-parking-index)
and ../vectors/vectors.json, written by the Go module github.com/tresor4k/airport-parking-index-go.
After a new edition, update GENERATED_AT and the counts of README.md (printed below), then run: cargo test
"""
import csv
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
HEADER = ("id,airport_iata,airport_city,airport_country,airport_vertical,name,city,postal_code,lat,lng,distance_km,"
          "shuttle,valet,covered,open_24h,keys_kept,ev_charging,online_booking,online_payment,website,last_verified,"
          "price_d3,price_d7,price_d14,price_currency,price_source_url,price_checked_at,price_stay_start,price_method")

src = (pathlib.Path(sys.argv[1]) if len(sys.argv) > 1
       else max((HERE.parent / "airport-parking-index" / "data").glob("airport-parking-index-*.csv")))
vectors = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else HERE.parent / "vectors" / "vectors.json"
raw = src.read_bytes()
text = raw.decode("utf-8-sig")  # the published file starts with a byte order mark
rows = list(csv.reader(text.splitlines(keepends=True)))
if ",".join(rows[0]) != HEADER:
    sys.exit(f"unexpected header in {src}: {rows[0]}")
if "\r" in text or not text.endswith("\n"):
    sys.exit(f"{src} must use LF line endings and end with a line feed")

(HERE / "data" / "airport-parking-index.csv").write_bytes(raw)
(HERE / "tests/vectors.json").write_bytes(vectors.read_bytes())

priced = [r for r in rows[1:] if any(r[21:24])]
dates = sorted(r[26][:10] for r in priced)
print(f"{len(rows) - 1} car parks, {len({r[1] for r in rows[1:]})} airports, {len({r[3] for r in rows[1:]})} countries, "
      f"{len(priced)} car parks with a price at {len({r[1] for r in priced})} airports, read {dates[0]} to {dates[-1]}")
