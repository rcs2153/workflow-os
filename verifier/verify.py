import datetime
import hashlib
import io
import json
import pathlib
import stat
import struct
import tarfile
import zipfile

ROOT = pathlib.Path(__file__).parent
EXPECTED = json.loads((ROOT / "expected-pair.json").read_text())
PACKAGE_FILES = {"LICENSE", "README.md", "PACKAGE-MANIFEST.json", "workflow-os", "install.sh", "uninstall.sh"}


def require(condition):
    if not condition:
        raise ValueError("exact package contract rejected")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def native_shape(binary, platform):
    if platform == "macos":
        require(len(binary) > 32 and binary[:4] == b"\xcf\xfa\xed\xfe")
        require(struct.unpack_from("<I", binary, 4)[0] == 0x0100000C)
        require(struct.unpack_from("<I", binary, 12)[0] == 2)
        return "Mach-O 64-bit executable arm64"
    require(platform == "linux" and len(binary) > 64 and binary[:6] == b"\x7fELF\x02\x01")
    require(struct.unpack_from("<H", binary, 18)[0] == 62)
    start = struct.unpack_from("<Q", binary, 32)[0]
    size, count = struct.unpack_from("<HH", binary, 54)
    require(start >= 64 and size == 56 and 0 < count <= 128 and start + size * count <= len(binary))
    require(all(struct.unpack_from("<I", binary, start + size * n)[0] != 3 for n in range(count)))
    return "ELF 64-bit x86-64 executable without PT_INTERP"


def verify(item):
    output = ROOT / "out" / item["target"]
    source, version = EXPECTED["source"], EXPECTED["version"]
    prefix = f"workflow-os-v{version}-{item['target']}"
    archive_name = prefix + ".tar.gz"
    checksum_name = archive_name + ".sha256"
    zip_path = output / "artifact.zip"
    require(zip_path.is_file() and not zip_path.is_symlink() and zip_path.stat().st_size == item["size"])
    require(digest(zip_path.read_bytes()) == item["zip"])
    expiry = datetime.datetime.fromisoformat(item["expires_at"].replace("Z", "+00:00"))
    require(expiry > datetime.datetime.now(datetime.timezone.utc))
    with zipfile.ZipFile(zip_path) as outer:
        entries = outer.infolist()
        require(len(entries) == 3 and {i.filename for i in entries} == {archive_name, checksum_name, "candidate-evidence.json"})
        require(all(not i.is_dir() and stat.S_IFMT(i.external_attr >> 16) in (0, stat.S_IFREG) for i in entries))
        require(outer.getinfo(archive_name).file_size <= 16 * 1024 * 1024)
        require(all(outer.getinfo(name).file_size <= 8192 for name in (checksum_name, "candidate-evidence.json")))
        archive, checksum, evidence_bytes = (outer.read(name) for name in (archive_name, checksum_name, "candidate-evidence.json"))
    archive_digest = digest(archive)
    require(checksum == f"{archive_digest}  {archive_name}\n".encode())
    evidence = json.loads(evidence_bytes)
    require(evidence["schema_version"] == "workflowos.dev/final-candidate-evidence/v1")
    require(evidence["source_commit"] == evidence["workflow_definition_commit"] == source)
    require(str(evidence["workflow_run_id"]) == str(item["run"]) and evidence["storage_artifact_name"] == item["name"])
    require(evidence["target"] == item["target"] and evidence["version"] == version)
    require(evidence["archive_name"] == archive_name and evidence["archive_sha256"] == archive_digest)
    require(evidence["retention_days"] == 7 and evidence["publication_authorized"] is False)

    members = {}
    expected_names = {prefix, *(f"{prefix}/{name}" for name in PACKAGE_FILES)}
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r|gz") as tar:
        for entry in tar:
            path = entry.name.rstrip("/")
            require(path in expected_names and path not in members)
            if path == prefix:
                require(entry.isdir() and entry.size == 0)
                members[path] = None
                continue
            limit = 64 * 1024 * 1024 if path.endswith("/workflow-os") else 1024 * 1024
            require(entry.isfile() and 0 < entry.size <= limit)
            data = tar.extractfile(entry).read()
            require(len(data) == entry.size)
            members[path] = data
    require(set(members) == expected_names)
    manifest = json.loads(members[prefix + "/PACKAGE-MANIFEST.json"])
    binary = members[prefix + "/workflow-os"]
    binary_digest = digest(binary)
    require(manifest["schema_version"] == "workflowos.dev/release-package/v1")
    require(manifest["product"] == "workflow-os" and manifest["posture"] == "final_candidate")
    require(manifest["source_commit"] == source and manifest["working_tree_clean"] is True)
    require(manifest["version"] == version and manifest["target"] == item["target"])
    require(manifest["binary_sha256"] == evidence["binary_sha256"] == binary_digest)
    require(manifest["install_override"] == "WORKFLOW_OS_INSTALL_DIR")
    machine = evidence["native_machine"]
    require(machine == ("arm64" if item["os"] == "macos" else "x86_64"))
    shape = native_shape(binary, item["os"])
    return output, archive_name, archive, checksum_name, checksum, evidence_bytes, {
        **item, "source": source, "version": version, "archive_name": archive_name,
        "archive_sha256": archive_digest, "binary_sha256": binary_digest,
        "evidence_sha256": digest(evidence_bytes), "native_header": shape,
        "binary_shape": evidence["binary_shape"], "publication_authorized": False,
        "native_tested_locally": False,
    }


if __name__ == "__main__":
    try:
        checked = [verify(item) for item in EXPECTED["pair"]]
        require(len(checked) == 1 and checked[0][-1]["os"] == "linux")
        for out, archive_name, archive, checksum_name, checksum, evidence, result in checked:
            for name, data in [(archive_name, archive), (checksum_name, checksum), ("candidate-evidence.json", evidence)]:
                with (out / name).open("xb") as stream:
                    stream.write(data)
        result = {"source": EXPECTED["source"], "version": EXPECTED["version"], "verified": [entry[-1] for entry in checked]}
        with (ROOT / "out" / "verified-pair.json").open("x") as stream:
            json.dump(result, stream, indent=2)
            stream.write("\n")
        print(json.dumps(result))
    except Exception:
        raise SystemExit("Exact package byte verification failed closed; retain original transfer for diagnosis.")
