# usage: python3 convert_bas.py BAS_kontoplan_2026_v2.xlsx [listOfAccounts.json] > bas2026.csv
import json, re, sys, openpyxl
AB_CHOICE = {2087: "Bunden överkursfond"}
def from_xlsx(path):
    accounts = {}
    for row in openpyxl.load_workbook(path, read_only=True).worksheets[0].iter_rows(values_only=True):
        for num, name in ((row[0], row[1]), (row[2], row[3])):
            m = re.fullmatch(r"(\d{4})#?", str(num).strip()) if num is not None else None
            if not m:
                continue
            n, clean = int(m.group(1)), re.sub(r"\s+", " ", str(name)).strip()
            if n in accounts and accounts[n] != clean:
                if n not in AB_CHOICE:
                    sys.exit(f"conflicting duplicate {n}: {accounts[n]!r} vs {clean!r}")
                clean = AB_CHOICE[n]
            accounts[n] = clean
    return accounts
def sru_from_json(path):
    return {a["accountNumber"]: a["SRU"]["INK2"] for a in json.load(open(path, encoding="utf-8"))["accounts"]}
def main():
    names = from_xlsx(sys.argv[1])
    sru = sru_from_json(sys.argv[2]) if len(sys.argv) > 2 else {}
    print("number;name;sru")
    for n in sorted(names):
        print(f"{n};{names[n]};{sru.get(n) or ''}")
main()
