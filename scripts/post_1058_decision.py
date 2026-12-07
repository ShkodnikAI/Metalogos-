#!/usr/bin/env python3
"""Post the owner's ZG-10 decision ((a)+(a)) to Metalogos issue #2206."""
import json, re, subprocess, sys, urllib.request

url = subprocess.run(["git", "-C", "/home/z/my-project", "remote", "get-url", "origin"],
                     capture_output=True, text=True).stdout.strip()
tok = re.search(r"://[^:]+:([^@]+)@", url).group(1)
H = {"Authorization": f"token {tok}", "User-Agent": "w", "Accept": "application/vnd.github+json"}
BASE = "https://api.github.com/repos/ShkodnikAI/Metalogos-/"

def get(path):
    return json.loads(urllib.request.urlopen(urllib.request.Request(BASE + path, headers=H)).read())

def post(path, payload):
    req = urllib.request.Request(BASE + path, data=json.dumps(payload).encode(),
                                 headers={**H, "Content-Type": "application/json"}, method="POST")
    return json.loads(urllib.request.urlopen(req).read())

# sanity: issue state and existing comments
issue = get("issues/2206")
print("issue:", issue["state"], "|", issue["title"][:70])
comments = get("issues/2206/comments?per_page=50")
for c in comments:
    print("existing comment by", c["user"]["login"], ":", c["body"][:80].replace("\n", " "))

BODY = """**Решение владельца (ZG-10, 2026-12-07) — оба пункта утверждаю, исполнение начинается.**

**D-1: вариант (a).** Схема таблицы задач объявляется в программе по ADR-0060 (`db { url }` + `schema` + `table`), язык создаёт её сам, additive-only, ручные правки не принимаются. Обоснование: ADR-0060 принят против двойного источника схемы; внешний DDL валит проверяемость паритета ступеней (одна батарея на KV и pg) и требует нового источника меток вне объёма наряда.

**D-2: вариант (a).** `job_ack` по reaped-задаче — громкий отказ `JOB_ACK_STALE` (audit-event). Обоснование: at-least-once должен быть видим; тихий no-op скрывает двойное исполнение и нарушает громкую модель ошибок (ADR-0198); эргономика воркера решается через `_or`/try. Уточнение границы: отказ срабатывает только по задаче, чей lease истёк (reaped или перезабрана); ack задачи, которую воркер ещё держит, — нормальный путь.

Изменение любого из решений после старта исполнения — новое решение владельца (контракт, не реализация). Титул коммита — по § «Порядок диспатча волны ZG-2»."""

if len(sys.argv) > 1 and sys.argv[1] == "--post":
    r = post("issues/2206/comments", {"body": BODY})
    print("POSTED comment id:", r["id"], "url:", r["html_url"])
else:
    print("dry-run body ok, use --post to publish")
