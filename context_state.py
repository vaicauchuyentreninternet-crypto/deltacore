"""Optional, local, single-writer run state. Does not execute or replay actions."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

INTERVAL = 10
HANDOFF_BYTES = 12_000  # Portable byte budget, not a model token guarantee.
RECAP_BYTES = 4_000
ID = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9_.-]{0,63}\Z")


def encode(x):
    return (json.dumps(x, ensure_ascii=False, allow_nan=False, separators=(",", ":")) + "\n").encode()


def atomic(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        temp = Path(f.name)
        try:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        except BaseException:
            f.close()
            temp.unlink(missing_ok=True)
            raise
    try:
        temp.replace(path)
    finally:
        temp.unlink(missing_ok=True)


def journal(root):
    path = root / "run.log"
    data = path.read_bytes() if path.exists() else b""
    # A partial tail from a crash is not a committed step.
    valid = data if not data or data.endswith(b"\n") else data[:data.rfind(b"\n")+1]
    rows = [json.loads(line) for line in valid.splitlines()]
    if any(x.get("step") != i for i, x in enumerate(rows, 1)):
        raise ValueError("journal sequence is invalid")
    return rows, valid


def read_ref(root, ref):
    if not re.fullmatch(r"[0-9a-f]{16}", ref):
        raise ValueError("invalid artifact ID")
    data = (root / "objects" / ref).read_bytes()
    if not hashlib.sha256(data).hexdigest().startswith(ref):
        raise ValueError("artifact hash mismatch")
    return data


def record(root, ident, artifact, note):
    if not ID.fullmatch(ident) or len(note.encode()) > 640:
        raise ValueError("invalid step ID or note exceeds 640 bytes")
    rows, raw = journal(root)
    data = artifact.read_bytes()
    ref = hashlib.sha256(data).hexdigest()[:16]
    for row in rows:
        if row["id"] == ident:
            if row["ref"] != ref or row["note"] != note or read_ref(root, ref) != data:
                raise ValueError("step already committed with different data")
            return row
    target = root / "objects" / ref
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists():
        if read_ref(root, ref) != data:
            raise ValueError("artifact ID collision")
    else:
        atomic(target, data)
    row = dict(step=len(rows)+1, id=ident, ref=ref, note=note)
    atomic(root / "run.log", raw + encode(row))
    return row


def handoff(root):
    rows, _ = journal(root)
    p = root / "checkpoint.json"
    cp = json.loads(p.read_bytes()) if p.exists() else None
    saved = cp["through"] if cp else 0
    if not 0 <= saved <= len(rows):
        raise ValueError("checkpoint is ahead of journal")
    # Older evidence remains available by ID via replay, not injected.
    visible = rows[max(saved, len(rows)-INTERVAL):]
    out = dict(checkpoint=cp, recent=visible, total_steps=len(rows),
               reset_due=len(rows)-saved>=INTERVAL)
    if len(encode(out)) > HANDOFF_BYTES:
        raise ValueError("handoff exceeds byte budget; shorten notes or recap")
    return out


def checkpoint(root, goal, next_step, recap_exe=None):
    if not goal.strip() or not next_step.strip():
        raise ValueError("goal and next step are required")
    if max(len(goal.encode()),len(next_step.encode())) > 900:
        raise ValueError("goal and next step must each fit 900 bytes")
    view = handoff(root)
    notes = [f'{r["id"]}: {r["note"]}' for r in view["recent"]]
    summary = "; ".join(notes).encode()[:RECAP_BYTES].decode("utf-8","ignore")
    engine = "local-notes"
    if recap_exe:
        p = subprocess.run([recap_exe], input=encode(dict(goal=goal,next=next_step,state=view)),
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=60, check=True)
        if not p.stdout.strip() or len(p.stdout) > RECAP_BYTES:
            raise ValueError("recap must be nonempty and within 4000 bytes")
        summary = p.stdout.decode("utf-8").strip()
        engine = "configured-recap"
    cp = dict(through=view["total_steps"],goal=goal,next=next_step,recap=summary,source=engine)
    root.mkdir(parents=True,exist_ok=True)
    atomic(root/"checkpoint.json", encode(cp))
    return cp


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--state",default="./state",type=Path)
    cmd=p.add_subparsers(dest="op",required=True)
    add=cmd.add_parser("record")
    add.add_argument("id")
    add.add_argument("file",type=Path)
    add.add_argument("--note",required=True)
    cp=cmd.add_parser("checkpoint")
    cp.add_argument("--goal",required=True)
    cp.add_argument("--next",required=True)
    cp.add_argument("--recap-exe",type=Path,help="trusted adapter: JSON stdin, short plain-text stdout")
    cmd.add_parser("resume")
    cmd.add_parser("replay")
    read=cmd.add_parser("read")
    read.add_argument("ref")
    a=p.parse_args()
    try:
        if a.op=="record":
            v=record(a.state,a.id,a.file,a.note)
        elif a.op=="checkpoint":
            v=checkpoint(a.state,a.goal,a.next,str(a.recap_exe.resolve()) if a.recap_exe else None)
        elif a.op=="resume":
            v=handoff(a.state)
        elif a.op=="replay":
            v=journal(a.state)[0]
        else:
            sys.stdout.buffer.write(read_ref(a.state,a.ref))
            return 0
        sys.stdout.buffer.write(encode(v))
        return 0
    except (OSError,ValueError,subprocess.SubprocessError) as e:
        print(f"context_state: {e}",file=sys.stderr)
        return 2

if __name__=="__main__":
    sys.exit(main())
