import hashlib
import json
import pathlib
import stat
import tarfile
import zipfile
import datetime

ROOT = pathlib.Path("out/linux-review")
PREFIX = "workflow-os-v0.4.0-preview.1-x86_64-unknown-linux-musl"
ARCHIVE = PREFIX + ".tar.gz"
EXPECTED = json.loads((pathlib.Path(__file__).parent / "candidate.json").read_text())


def require(condition):
    if not condition:
        raise ValueError("package_contract_rejected")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def validate_tar_layout(members):
    expected = {PREFIX, *[PREFIX + "/" + n for n in ("LICENSE", "README.md", "PACKAGE-MANIFEST.json", "workflow-os", "install.sh", "uninstall.sh")]}
    require(len(members) == len(expected) and {m.name.rstrip("/") for m in members} == expected)
    require(all(m.isdir() if m.name.rstrip("/") == PREFIX else m.isfile() for m in members))
    require(all(0 <= m.size <= 64 * 1024 * 1024 for m in members))
    require(sum(m.size for m in members) <= 80 * 1024 * 1024)


def verify_extract(root=ROOT):
    receipt = json.loads((root / "transport.json").read_text())
    require(all(receipt.get(k) == v for k, v in EXPECTED.items()))
    require(datetime.datetime.fromisoformat(receipt["expires_at"].replace("Z", "+00:00")) > datetime.datetime.now(datetime.timezone.utc))
    data = (root / "artifact.zip").read_bytes()
    require(sha(data) == receipt["zip"] and len(data) == receipt["size"])
    with zipfile.ZipFile(root / "artifact.zip") as z:
        names = [ARCHIVE, ARCHIVE + ".sha256", "candidate-evidence.json"]
        require(sorted(z.namelist()) == sorted(names))
        for item in z.infolist():
            require(not stat.S_ISLNK(item.external_attr >> 16))
            require(item.file_size <= 12 * 1024 * 1024)
        archive = z.read(ARCHIVE)
        evidence_bytes = z.read("candidate-evidence.json")
        evidence = json.loads(evidence_bytes)
        require(sha(archive) == receipt["archive"])
        require(sha(evidence_bytes) == receipt["evidence"])
        require(z.read(ARCHIVE + ".sha256").decode().strip() == sha(archive) + "  " + ARCHIVE)
        require(evidence["schema_version"] == "workflowos.dev/final-candidate-evidence/v1")
        require(evidence["source_commit"] == evidence["workflow_definition_commit"] == receipt["source"])
        require(evidence["target"] == receipt["target"] and evidence["version"] == receipt["version"])
        require(int(evidence["workflow_run_id"]) == receipt["run"])
        require(evidence["archive_name"] == ARCHIVE and evidence["archive_sha256"] == receipt["archive"])
        require(evidence["binary_sha256"] == receipt["binary"] and evidence["publication_authorized"] is False)
        require(evidence["storage_artifact_name"] == "workflow-os-v0.4.0-preview.1-linux-" + receipt["source"])
        require(evidence["native_machine"] == "x86_64" and evidence["retention_days"] == 7)
        (root / ARCHIVE).write_bytes(archive)
    with tarfile.open(root / ARCHIVE, "r:gz") as t:
        members = t.getmembers()
        validate_tar_layout(members)
        manifest = json.load(t.extractfile(PREFIX + "/PACKAGE-MANIFEST.json"))
        require(manifest["schema_version"] == "workflowos.dev/release-package/v1")
        require(manifest["source_commit"] == receipt["source"] and manifest["working_tree_clean"] is True)
        require(manifest["target"] == receipt["target"] and manifest["version"] == receipt["version"])
        require(manifest["posture"] == "final_candidate")
        require(manifest["product"] == "workflow-os" and manifest["binary_sha256"] == receipt["binary"])
        require(sha(t.extractfile(PREFIX + "/workflow-os").read()) == receipt["binary"])
        destination = root / "package"
        destination.mkdir(mode=0o700)
        for member in members:
            if member.isdir():
                continue
            name = pathlib.PurePosixPath(member.name).name
            output = destination / name
            with output.open("xb") as f:
                f.write(t.extractfile(member).read())
            output.chmod(0o755 if name in ("workflow-os", "install.sh", "uninstall.sh") else 0o600)
    print("exact_package_identity_verified")


if __name__ == "__main__":
    try:
        verify_extract()
    except Exception:
        raise SystemExit("linux_review_extraction_failed_closed")
