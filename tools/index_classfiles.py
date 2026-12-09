#!/usr/bin/env python3
"""Index JVM class-file declarations without decompiling or copying implementation code."""
from __future__ import annotations
import argparse, pathlib, struct


def parse(path: pathlib.Path):
    data = path.read_bytes(); pos = 0
    def take(fmt):
        nonlocal pos
        size = struct.calcsize('>' + fmt); out = struct.unpack_from('>' + fmt, data, pos); pos += size
        return out[0] if len(out) == 1 else out
    def utf(i):
        v = cp[i]
        return v[1] if v and v[0] == 1 else f'#{i}'
    if take('I') != 0xCAFEBABE: raise ValueError('bad class magic')
    minor, major, count = take('HHH'); cp = [None] * count; i = 1
    while i < count:
        tag = take('B')
        if tag == 1:
            n = take('H'); raw = data[pos:pos+n]; pos += n
            cp[i] = (tag, raw.decode('utf-8', 'replace'))
        elif tag in (3, 4): take('I'); cp[i] = (tag, None)
        elif tag in (5, 6): take('Q'); cp[i] = (tag, None); i += 1
        elif tag in (7, 8, 16, 19, 20): cp[i] = (tag, take('H'))
        elif tag in (9, 10, 11, 12, 17, 18): cp[i] = (tag, take('HH'))
        elif tag == 15: cp[i] = (tag, take('BH'))
        else: raise ValueError(f'unknown constant pool tag {tag}')
        i += 1
    def cls(i):
        v = cp[i]; return utf(v[1]) if v and v[0] == 7 else 'java/lang/Object'
    access, this_i, super_i = take('HHH')
    name, parent = cls(this_i), cls(super_i) if super_i else '-'
    interfaces = [cls(take('H')) for _ in range(take('H'))]
    def members():
        nonlocal pos
        out=[]
        for _ in range(take('H')):
            flags, ni, di, ac = take('HHHH'); n, d = utf(ni), utf(di)
            for _ in range(ac):
                take('H'); length = take('I'); pos += length
            out.append((flags,n,d))
        return out
    fields = members(); methods = members()
    referenced = sorted({cls(j) for j, entry in enumerate(cp) if entry and entry[0] == 7})
    return major, name, parent, interfaces, fields, methods, referenced


def main():
    ap=argparse.ArgumentParser(); ap.add_argument('root', type=pathlib.Path); ap.add_argument('--out',type=pathlib.Path,default=pathlib.Path('analysis'))
    a=ap.parse_args(); classes=[]; errors=[]
    for p in sorted(a.root.rglob('*.class')):
        try: classes.append(parse(p))
        except Exception as e: errors.append((str(p),str(e)))
    a.out.mkdir(parents=True,exist_ok=True)
    with (a.out/'CLASS_INDEX.md').open('w') as f:
        f.write('# Class index (automatically parsed declarations)\n\n')
        f.write('Generated from the user-provided archive. Internal/obfuscated names are preserved. This is declaration metadata, not decompiled source.\n\n')
        f.write('| Class | Superclass | Interfaces | Class-file major | Fields | Methods |\n|---|---|---|---:|---:|---:|\n')
        for ver,n,base,ifs,fields,methods,refs in classes:
            f.write(f'| `{n}` | `{base}` | {", ".join(f"`{x}`" for x in ifs) or "—"} | {ver} | {len(fields)} | {len(methods)} |\n')
        if errors: f.write(f'\nParser errors: {len(errors)} (see `index-errors.txt`).\n')
    with (a.out/'METHOD_INDEX.md').open('w') as f:
        f.write('# Method and field declaration index\n\nDescriptors are JVM descriptors. Constructors and class initializers are preserved. Bodies and code are intentionally not emitted.\n')
        for ver,n,base,ifs,fields,methods,refs in classes:
            f.write(f'\n## `{n}`\n\nSuperclass: `{base}`; interfaces: {", ".join(f"`{x}`" for x in ifs) or "none"}.\n\n')
            if fields:
                f.write('Fields:\n')
                for flags,name,desc in fields: f.write(f'- `{name}: {desc}` (access `0x{flags:04x}`)\n')
            f.write('Methods:\n')
            for flags,name,desc in methods: f.write(f'- `{name}{desc}` (access `0x{flags:04x}`)\n')
    names = {item[1] for item in classes}
    package_edges = {}
    for ver,n,base,ifs,fields,methods,refs in classes:
        src = n.rpartition('/')[0] or '(default/obfuscated)'
        for ref in refs:
            if ref in names and ref != n:
                dst = ref.rpartition('/')[0] or '(default/obfuscated)'
                if src != dst:
                    package_edges[(src,dst)] = package_edges.get((src,dst),0) + 1
    with (a.out/'DEPENDENCY_GRAPH.md').open('w') as f:
        f.write('# Static class-reference dependency summary\n\n')
        f.write('Edges are class references present in constant pools, aggregated by package. They are not proof of executed calls or runtime reachability.\n\n')
        f.write(f'- Parsed class files: {len(classes)}\n- Cross-package edges: {sum(package_edges.values())}\n\n')
        f.write('| Source package | Referenced package | Class-reference count |\n|---|---|---:|\n')
        for (src,dst),count in sorted(package_edges.items(), key=lambda x:(-x[1],x[0])):
            f.write(f'| `{src}` | `{dst}` | {count} |\n')
    (a.out/'index-errors.txt').write_text('\n'.join(f'{p}: {e}' for p,e in errors)+'\n')
    print(f'Indexed {len(classes)} classes; {len(errors)} parse errors; output {a.out}')
if __name__=='__main__': main()
