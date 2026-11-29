import collections
import hashlib
import json
import pathlib
import sqlite3
import sys

source = pathlib.Path(sys.argv[1]).resolve()
database = pathlib.Path(sys.argv[2]).resolve()
connection = sqlite3.connect(database.as_uri() + '?mode=ro&immutable=1', uri=True)
assert connection.execute('PRAGMA integrity_check').fetchall() == [('ok',)]


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), ensure_ascii=True)


results = []
for family, table, count in [('events', 'events', 10), ('work_reports', 'work_report_artifacts', 1)]:
    files = sorted((source / family).rglob('*.json'))
    original = [json.loads(p.read_text()) for p in files]
    migrated = [json.loads(row[0]) for row in connection.execute('SELECT payload FROM ' + table)]
    left = collections.Counter(canonical(value) for value in original)
    right = collections.Counter(canonical(value) for value in migrated)
    assert len(files) == count and len(migrated) == count and left == right, family
    results.append({'family': family, 'table': table, 'source_count': len(files), 'sqlite_count': len(migrated),
                    'canonical_multisets_equal': True,
                    'canonical_payload_sha256': hashlib.sha256(canonical(sorted(left.elements())).encode()).hexdigest(),
                    'source_payloads': original, 'sqlite_payloads': migrated})
connection.close()
print(json.dumps({'integrity_check': 'ok', 'database': str(database), 'source': str(source), 'families': results}))
