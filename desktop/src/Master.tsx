import { FormEvent, useCallback, useEffect, useState } from "react";
import { api, ApiError, Row, Session } from "./api";
import type { Field, Lookups, Resource } from "./resources";

type Value = string | boolean | string[];
type Values = Record<string, Value>;

interface Props {
  resource: Resource;
  session: Session;
  canWrite: boolean;
  online: boolean;
  onExpired: () => void;
}

function toValues(fields: Field[], row: Row | null): Values {
  return Object.fromEntries(
    fields.map((field) => {
      const value = row ? row[field.name] : field.initial;
      if (field.type === "checkbox") return [field.name, value === true];
      if (field.type === "multi") return [field.name, Array.isArray(value) ? value.map(String).sort() : []];
      return [field.name, value === null || value === undefined ? "" : String(value)];
    }),
  );
}

/** New records send only filled fields; changes send only what differs, plus the version. */
function toBody(fields: Field[], values: Values, row: Row | null): Row {
  const before = row ? toValues(fields, row) : null;
  const body: Row = {};
  for (const field of fields) {
    if (!row && field.editOnly) continue;
    const value = values[field.name];
    if (before ? String(value) === String(before[field.name]) : value === "") continue;
    if (value === "") body[field.name] = null;
    else body[field.name] = field.type === "number" ? Number(value) : value;
  }
  if (row) body.version = row.version;
  return body;
}

interface Choice {
  key: string;
  label: string;
  group: string;
}

function choices(field: Field, lookups: Lookups): Choice[] {
  if (field.options) return field.options.map(([key, label]) => ({ key, label, group: "" }));
  const source = field.source;
  if (!source) return [];
  return (lookups[source.path] ?? []).map((row) => ({
    key: String(row[source.key ?? "id"]),
    label: source.label(row, lookups),
    group: source.group?.(row) ?? "",
  }));
}

function MultiChoice({ field, lookups, value, disabled, onChange }: {
  field: Field;
  lookups: Lookups;
  value: string[];
  disabled: boolean;
  onChange: (next: string[]) => void;
}) {
  const all = choices(field, lookups);
  const groups = [...new Set(all.map((c) => c.group))];
  const toggle = (key: string) =>
    onChange((value.includes(key) ? value.filter((v) => v !== key) : [...value, key]).sort());
  return (
    <fieldset disabled={disabled}>
      <legend>{field.label}</legend>
      <div className="groups">
        {groups.map((group) => (
          <div key={group}>
            {group && <strong>{group}</strong>}
            {all.filter((c) => c.group === group).map((c) => (
              <label key={c.key} className="checkbox">
                <span>{c.label}</span>
                <input type="checkbox" name={field.name} value={c.key} checked={value.includes(c.key)} onChange={() => toggle(c.key)} />
              </label>
            ))}
          </div>
        ))}
      </div>
    </fieldset>
  );
}

function cell(field: Field, row: Row, lookups: Lookups): string {
  const value = row[field.name];
  if (field.type === "checkbox") return value ? "Ya" : "Tidak";
  if (field.type === "select") {
    return choices(field, lookups).find((c) => c.key === value)?.label ?? "-";
  }
  if (field.type === "multi") {
    const keys = Array.isArray(value) ? value.map(String) : [];
    return choices(field, lookups).filter((c) => keys.includes(c.key)).map((c) => c.label).join(", ") || "-";
  }
  return value === null ? "-" : String(value);
}

export default function Master({ resource, session, canWrite, online, onExpired }: Props) {
  const [rows, setRows] = useState<Row[]>([]);
  const [lookups, setLookups] = useState<Lookups>({});
  // The record in the form. `row: null` is a new record.
  const [editing, setEditing] = useState<{ row: Row | null; values: Values } | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  const fail = useCallback(
    (e: unknown) => {
      if (e instanceof ApiError && e.status === 401) onExpired();
      else setError(e instanceof Error ? e.message : String(e));
    },
    [onExpired],
  );

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      // Floor labels need buildings, so those are loaded together with floors.
      const paths = resource.fields.flatMap((f) => (f.source ? [f.source.path] : []));
      if (paths.includes("/floors")) paths.push("/buildings");
      const loaded = await Promise.all(paths.map((p) => api<Row[]>(session, "GET", p)));
      setLookups(Object.fromEntries(paths.map((p, i) => [p, loaded[i]])));
      const data = await api<Row[] | Row>(session, "GET", resource.path);
      if (resource.single) {
        const row = data as Row;
        setEditing({ row, values: toValues(resource.fields, row) });
      } else {
        setRows(data as Row[]);
        setEditing(null);
      }
    } catch (e) {
      fail(e);
    } finally {
      setLoading(false);
    }
  }, [resource, session, fail]);

  useEffect(() => {
    void load();
  }, [load]);

  function open(row: Row | null) {
    setError("");
    setNotice("");
    setEditing({ row, values: toValues(resource.fields, row) });
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!editing || saving) return;
    const { row, values } = editing;
    const body = toBody(resource.fields, values, row);
    setError("");
    setNotice("");
    if (row && Object.keys(body).length === 1) {
      setError("Tidak ada data yang diubah.");
      return;
    }
    setSaving(true);
    try {
      const path = row && !resource.single ? `${resource.path}/${row.id}` : resource.path;
      await api(session, row ? "PATCH" : "POST", path, body);
      await load();
      setNotice("Data tersimpan.");
    } catch (e) {
      fail(e);
    } finally {
      setSaving(false);
    }
  }

  const columns = resource.fields.filter((f) => f.column);
  const disabled = !canWrite || !online || saving;

  return (
    <section>
      <header className="title">
        <h2>{resource.title}</h2>
        {!resource.single && canWrite && (
          <button onClick={() => open(null)} disabled={!online || loading}>
            Tambah
          </button>
        )}
        <button className="secondary" onClick={() => void load()} disabled={loading}>
          Muat ulang
        </button>
      </header>

      {error && <p className="error" role="alert">{error}</p>}
      {notice && <p className="notice" role="status">{notice}</p>}
      {loading && <p>Memuat...</p>}

      {editing && (
        <form onSubmit={save}>
          {!resource.single && <h3>{editing.row ? "Ubah data" : "Data baru"}</h3>}
          <div className="fields">
            {resource.fields.filter((f) => editing.row || !f.editOnly).map((field) => {
              const value = editing.values[field.name];
              const set = (next: Value) =>
                setEditing({ ...editing, values: { ...editing.values, [field.name]: next } });
              const common = {
                name: field.name,
                required: field.required === true || (field.required === "create" && !editing.row),
                disabled: !canWrite || (field.createOnly === true && editing.row !== null),
              };
              if (field.type === "multi") {
                return (
                  <MultiChoice key={field.name} field={field} lookups={lookups} value={value as string[]} disabled={!canWrite} onChange={set} />
                );
              }
              return (
                <label key={field.name} className={field.type}>
                  <span>{field.label}</span>
                  {field.type === "checkbox" ? (
                    <input {...common} required={false} type="checkbox" checked={value === true} onChange={(e) => set(e.target.checked)} />
                  ) : field.type === "select" ? (
                    <select {...common} value={String(value)} onChange={(e) => set(e.target.value)}>
                      <option value="">Pilih...</option>
                      {choices(field, lookups).map((c) => (
                        <option key={c.key} value={c.key}>{c.label}</option>
                      ))}
                    </select>
                  ) : field.type === "textarea" ? (
                    <textarea {...common} value={String(value)} onChange={(e) => set(e.target.value)} />
                  ) : (
                    <input {...common} type={field.type} step={field.type === "number" ? "any" : undefined} autoComplete={field.type === "password" ? "new-password" : "off"} value={String(value)} onChange={(e) => set(e.target.value)} />
                  )}
                  {field.hint && <small>{field.hint}</small>}
                </label>
              );
            })}
          </div>
          {canWrite && (
            <div className="actions">
              <button type="submit" disabled={disabled}>
                {saving ? "Menyimpan..." : "Simpan"}
              </button>
              {!resource.single && (
                <button type="button" className="secondary" onClick={() => setEditing(null)}>
                  Batal
                </button>
              )}
            </div>
          )}
        </form>
      )}

      {!resource.single && !loading && (
        <table>
          <thead>
            <tr>
              {columns.map((f) => <th key={f.name}>{f.label}</th>)}
              {resource.extraColumns?.map((c) => <th key={c.name}>{c.label}</th>)}
              {canWrite && <th>Aksi</th>}
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={String(row.id)}>
                {columns.map((f) => <td key={f.name}>{cell(f, row, lookups)}</td>)}
                {resource.extraColumns?.map((c) => <td key={c.name}>{String(row[c.name])}</td>)}
                {canWrite && (
                  <td>
                    <button className="secondary" onClick={() => open(row)}>Ubah</button>
                  </td>
                )}
              </tr>
            ))}
            {rows.length === 0 && (
              <tr>
                <td colSpan={20}>Belum ada data.</td>
              </tr>
            )}
          </tbody>
        </table>
      )}
    </section>
  );
}
