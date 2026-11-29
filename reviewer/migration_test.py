import hashlib
import json
import pathlib
import sqlite3
import subprocess
import sys
import tempfile
import unittest


class ComparisonTests(unittest.TestCase):
    def exercise(self, mismatch=False, missing=False):
        with tempfile.TemporaryDirectory(prefix='reviewer-migration-', dir='/private/tmp' if sys.platform == 'darwin' else '/tmp') as tmp:
            root = pathlib.Path(tmp)
            source = root / 'state'
            database = root / 'state.sqlite'
            conn = sqlite3.connect(database)
            for family, table, count in [('events', 'events', 10), ('work_reports', 'work_report_artifacts', 1)]:
                (source / family).mkdir(parents=True)
                conn.execute('CREATE TABLE ' + table + ' (payload TEXT)')
                for i in range(count):
                    payload = {'run_id': 'synthetic', 'sequence': i, 'family': family}
                    if not (missing and family == 'events' and i == 9):
                        (source / family / (str(i) + '.json')).write_text(json.dumps(payload))
                    if mismatch and family == 'work_reports':
                        payload['run_id'] = 'different'
                    conn.execute('INSERT INTO ' + table + ' VALUES (?)', [json.dumps(payload)])
            conn.commit()
            conn.close()
            before = hashlib.sha256(database.read_bytes()).hexdigest()
            result = subprocess.run([sys.executable, '-B', str(pathlib.Path(__file__).with_name('compare-migration.py')), str(source), str(database)], capture_output=True, text=True)
            self.assertEqual(hashlib.sha256(database.read_bytes()).hexdigest(), before)
            return result

    def test_equal_payloads_are_verified_read_only(self):
        result = self.exercise()
        self.assertEqual(result.returncode, 0, result.stderr)
        data = json.loads(result.stdout)
        self.assertEqual(data['integrity_check'], 'ok')
        self.assertTrue(all(f['canonical_multisets_equal'] for f in data['families']))

    def test_wrong_report_is_rejected(self):
        self.assertNotEqual(self.exercise(mismatch=True).returncode, 0)

    def test_missing_event_is_rejected(self):
        self.assertNotEqual(self.exercise(missing=True).returncode, 0)


if __name__ == '__main__':
    unittest.main()
