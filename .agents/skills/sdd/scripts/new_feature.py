"""Create a Zest feature from the SDD skill and register it in the index."""

import argparse
from pathlib import Path
import re
import tempfile


def scaffold(slug, title):
    specs = Path("docs/specs")
    index = specs / "README.md"
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", slug):
        raise ValueError("Use a lowercase kebab-case slug.")
    if not title or any(c in title for c in "|[]\r\n"):
        raise ValueError("Use a single-line plain title without pipes or brackets.")

    original = index.read_text(encoding="utf-8")
    folders = {}
    for path in specs.iterdir():
        if not path.is_dir() or path.name.startswith("."):
            continue
        number, _, name = path.name.partition("-")
        if not re.fullmatch(r"[0-9]{3}", number) or not name or number in folders:
            raise ValueError(f"Check the feature ID of {path}.")
        if name == slug:
            raise ValueError(f"Feature already exists at {path}.")
        folders[number] = path.name

    rows = re.findall(r"^\| (\d{3}) \| .*?\]\(([^/]+)/spec\.md\)", original, re.M)
    if len(rows) != len(folders) or dict(rows) != folders:
        raise ValueError("Reconcile the feature index and directories first.")
    next_id = int(max(folders, default="000")) + 1
    if next_id > 999:
        raise ValueError("No three-digit feature ID remains.")
    code = f"{next_id:03}"
    folder = specs / f"{code}-{slug}"
    files = {}
    skill = Path(__file__).resolve().parents[1] / "SKILL.md"
    outlines = re.findall(
        r"^### (spec|plan|tasks)\.md\n\n```markdown\n(.*?)^```$",
        skill.read_text(encoding="utf-8"),
        re.M | re.S,
    )
    if sorted(kind for kind, _ in outlines) != ["plan", "spec", "tasks"]:
        raise ValueError("Expected one outline per document in SKILL.md.")
    for kind, text in outlines:
        heading, body = text.split("\n", 1)
        heading = heading.replace("<NNN>", code).replace("<Tên tính năng>", title)
        links = "[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md)"
        files[kind] = f"{heading}\n\n{links}\n\n> Bản nháp\n{body}"

    name = folder.name
    row = (f"| {code} | [{title}]({name}/spec.md) | [Plan]({name}/plan.md) "
           f"| [Tasks]({name}/tasks.md) | — |\n")
    with tempfile.TemporaryDirectory(dir=specs, prefix=".sdd-") as temp:
        stage = Path(temp)
        pending = stage / "README.md"
        pending.write_text(original.rstrip("\n") + "\n" + row, encoding="utf-8")
        folder.mkdir()
        created = []
        try:
            for kind, content in files.items():
                target = folder / f"{kind}.md"
                with target.open("x", encoding="utf-8") as output:
                    created.append(target)
                    output.write(content)
            if index.read_text(encoding="utf-8") != original:
                raise ValueError("Index changed. Check it and retry.")
            pending.replace(index)
        except Exception:
            for path in created:
                path.unlink()
            folder.rmdir()
            raise
    return folder


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("slug")
    parser.add_argument("title")
    args = parser.parse_args()
    try:
        lock = Path("docs/specs/.sdd-lock")
        lock.mkdir()
        try:
            print(scaffold(args.slug, args.title.strip()))
        finally:
            lock.rmdir()
    except (OSError, ValueError) as error:
        parser.error(str(error))
