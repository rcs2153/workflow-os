import collections
import json
import pathlib
import sqlite3
import sys

source = pathlib.Path(sys.argv[1]).resolve()
database = pathlib.Path(sys.argv[2]).resolve()
connection = sqlite3.connect(database.as_uri() + "?mode=ro&immutable=1", uri=True)


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


for family, table, expected in [("events", "events", 10), ("work_reports", "work_report_artifacts", 1)]:
    files = list((source / family).rglob("*.json"))
    original = collections.Counter(canonical(json.loads(p.read_text())) for p in files)
    migrated = collections.Counter(canonical(json.loads(row[0])) for row in connection.execute("SELECT payload FROM " + table))
    if len(files) != expected or sum(migrated.values()) != expected or original != migrated:
        raise SystemExit("migration_payload_identity_failed")
connection.close()
print("ten_events_one_report_payloads_equal")
