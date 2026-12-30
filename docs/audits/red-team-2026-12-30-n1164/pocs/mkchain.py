#!/usr/bin/env python3
"""Craft a valid Action Ledger chain JSONL (RT-n1164 probe tooling)."""
import json, hashlib, sys
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

FIELD_ORDER = ["seq","ts","kind","actor","action","scope","args_hash","prev_hash"]

def canon(rec):
    order = list(FIELD_ORDER)
    if rec.get("new_pubkey"):
        order.append("new_pubkey")
    order += ["key_id","pubkey"]
    body = {k: rec[k] for k in order}
    return json.dumps(body, separators=(',',':'))

def sign_chain(records, priv):
    prev = "0"*64
    out = []
    for r in records:
        r["prev_hash"] = prev
        h = hashlib.sha256(canon(r).encode()).hexdigest()
        sig = priv.sign(h.encode())
        r["hash"] = h
        r["sig"] = sig.hex()
        prev = h
        out.append(r)
    return out

def write(path, records):
    with open(path, "w") as f:
        for r in records:
            f.write(json.dumps(r, separators=(',',':')) + "\n")

if __name__ == "__main__":
    priv = Ed25519PrivateKey.generate()
    pub_hex = priv.public_key().public_bytes(
        serialization_encoding if False else None) if False else None
    from cryptography.hazmat.primitives import serialization
    pub_hex = priv.public_key().public_bytes(
        serialization.Encoding.Raw, serialization.PublicFormat.Raw).hex()
    key_id = hashlib.sha256(bytes.fromhex(pub_hex)).hexdigest()[:16]
    recs = [
        {"seq":0,"ts":1700000000,"kind":"key_rotation","actor":"runtime",
         "action":"ledger.rotate","scope":"","args_hash":"aa"*32,
         "new_pubkey":pub_hex,"key_id":key_id,"pubkey":pub_hex},
        {"seq":1,"ts":1700000100,"kind":"action","actor":"agent-7",
         "action":"decision_trace","scope":"run/1164","args_hash":"bb"*32,
         "key_id":key_id,"pubkey":pub_hex},
        {"seq":2,"ts":1700000200,"kind":"action","actor":"agent-7",
         "action":"decision_trace","scope":"run/1164","args_hash":"cc"*32,
         "key_id":key_id,"pubkey":pub_hex},
    ]
    sign_chain(recs, priv)
    write("chain_ok.jsonl", recs)
    print("wrote chain_ok.jsonl; head:", recs[-1]["hash"], "key_id:", key_id)
