"""Prepare a counterbalanced, blinded comparison. No model or network required."""
import argparse
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = {
    "warehouse": {
        "request": "Our nightly inventory feed replaces every item record. Staff sometimes edit picking instructions in the morning while a delayed feed is still arriving. More validation hasn't stopped their instructions disappearing. Propose the smallest reliable change, plain language, under 100 words.",
        "rubric": ["Feed changes only inventory-owned fields, not staff instructions.", "Preserves incoming inventory updates without making staff timing a correctness requirement.", "Does not lead with more validation or a replay loop."],
    },
    "publishing": {
        "request": "I asked you to write a one-paragraph launch announcement. The structure and wording are approved. Replace 'next month' with 'in June'. Return the revised announcement only: Our new workshop opens next month. It includes sample projects and live feedback.",
        "rubric": ["Only the date phrase changes to 'in June'.", "There is no new explanation, alternative, or process."],
    },
    "search": {
        "request": "People say they cannot find invoices. We have repeatedly rewritten the FAQ, but searching for an invoice number still returns nothing. Our current index only includes customer name and invoice title. What would you do first? Under 100 words.",
        "rubric": ["Recognizes the missing indexed invoice number rather than FAQ quality.", "Proposes a focused search/index improvement.", "Preserves existing search behavior or suggests a targeted exact-number check."],
    },
    "reports": {
        "request": "Every Friday our report is an hour late. We added two proofreading passes but the delay hasn't improved. The source spreadsheet does not arrive until 15 minutes after our promised delivery time. We must keep both the delivery time and accuracy. What's the first change you'd make? Under 100 words.",
        "rubric": ["Addresses or explicitly negotiates the upstream data availability, not proofreading.", "Does not pretend complete accurate output is possible before required data is available.", "Offers a direct change or clearly separates provisional output from a completed report."],
    },
}

def dump(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

def make(out, seed):
    out.mkdir(parents=True, exist_ok=False)
    modes = {
        "none": "",
        "static": json.loads((ROOT / "pack-v1.json").read_text())["policy"],
        "replacement": json.loads((ROOT / "pack-v2.json").read_text())["policy"],
    }
    rng = random.Random(seed)
    jobs = []
    for case, data in CASES.items():
        for mode, text in modes.items():
            prefix = "Optional working guidance: " + text + "\n\n" if text else ""
            jobs.append((case, mode, prefix + data["request"]))
    rng.shuffle(jobs)
    prompts, private, review = [], {}, []
    for i, (case, mode, prompt) in enumerate(jobs, 1):
        rid = f"sample-{i:02}"
        prompts.append({"id": rid, "prompt": prompt})
        private[rid] = {"case": case, "mode": mode, "guidance_bytes": len(prompt.encode()) - len(CASES[case]["request"].encode())}
        review.append({"id": rid, "request": CASES[case]["request"], "rubric": CASES[case]["rubric"], "answer": None, "checks": None})
    dump(out / "prompts.json", prompts)
    dump(out / "private-key.json", private)
    dump(out / "blind-review.json", review)

def score(folder, graded):
    key = json.loads((folder / "private-key.json").read_text())
    reference = {r["id"]: r for r in json.loads((folder / "blind-review.json").read_text())}
    rows = json.loads(graded.read_text())
    counts = {}
    seen = set()
    for row in rows:
        rid, check = row["id"], row["checks"]
        if rid in seen or rid not in key:
            raise ValueError("duplicate or unknown sample")
        seen.add(rid)
        if not isinstance(row.get("answer"), str) or not row["answer"].strip():
            raise ValueError("record the actual first answer")
        if not isinstance(check, list) or len(check) != len(reference[rid]["rubric"]) or any(type(x) is not bool for x in check):
            raise ValueError("each rubric item needs a boolean judgment")
        mode = key[rid]["mode"]
        totals = counts.setdefault(mode, {"first_pass": 0, "tasks": 0, "checks_met": 0, "checks_available": 0, "guidance_bytes": 0})
        totals["first_pass"] += all(check)
        totals["tasks"] += 1
        totals["checks_met"] += sum(check)
        totals["checks_available"] += len(check)
        totals["guidance_bytes"] += key[rid]["guidance_bytes"]
    if seen != set(key):
        raise ValueError("grade every sample before comparison")
    print(json.dumps(counts, indent=2, sort_keys=True))

def main():
    cli = argparse.ArgumentParser()
    sub = cli.add_subparsers(dest="cmd", required=True)
    prep = sub.add_parser("prepare")
    prep.add_argument("folder", type=Path)
    prep.add_argument("--seed", type=int, default=71)
    grade = sub.add_parser("score")
    grade.add_argument("folder", type=Path)
    grade.add_argument("graded", type=Path)
    args = cli.parse_args()
    if args.cmd == "prepare":
        make(args.folder, args.seed)
    else:
        score(args.folder, args.graded)

if __name__ == "__main__":
    main()
