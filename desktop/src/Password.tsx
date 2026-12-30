import { FormEvent, useState } from "react";
import { api, ApiError, Session } from "./api";

export default function Password({ session, online, onExpired }: {
  session: Session;
  online: boolean;
  onExpired: () => void;
}) {
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [repeat, setRepeat] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (saving) return;
    setError("");
    setNotice("");
    if (next !== repeat) {
      setError("Password baru dan ulangannya tidak sama.");
      return;
    }
    setSaving(true);
    try {
      await api(session, "POST", "/auth/password", { current_password: current, new_password: next });
      setCurrent("");
      setNext("");
      setRepeat("");
      setNotice("Password diganti. Session di komputer lain sudah ditutup.");
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) onExpired();
      else setError(e instanceof Error ? e.message : String(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <section>
      <header className="title">
        <h2>Ganti Password</h2>
      </header>
      {error && <p className="error" role="alert">{error}</p>}
      {notice && <p className="notice" role="status">{notice}</p>}
      <form onSubmit={submit}>
        <div className="fields">
          <label>
            <span>Password saat ini</span>
            <input name="current" type="password" required autoComplete="current-password" value={current} onChange={(e) => setCurrent(e.target.value)} />
          </label>
          <label>
            <span>Password baru</span>
            <input name="next" type="password" required minLength={8} autoComplete="new-password" value={next} onChange={(e) => setNext(e.target.value)} />
          </label>
          <label>
            <span>Ulangi password baru</span>
            <input name="repeat" type="password" required autoComplete="new-password" value={repeat} onChange={(e) => setRepeat(e.target.value)} />
          </label>
        </div>
        <button type="submit" disabled={saving || !online}>{saving ? "Menyimpan..." : "Simpan"}</button>
      </form>
    </section>
  );
}
