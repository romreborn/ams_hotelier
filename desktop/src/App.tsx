import { FormEvent, useCallback, useEffect, useState } from "react";
import { api, Session } from "./api";
import Master from "./Master";
import Password from "./Password";
import { resources } from "./resources";

interface Property {
  id: string;
  code: string;
  name: string;
  permissions: string[];
}

interface SignedIn {
  server: string;
  token: string;
  fullName: string;
  properties: Property[];
}

const SERVER_KEY = "ams.server";
/** Path of the change password screen, which is not a master resource. */
const PASSWORD = "password";

function Login({ notice, onDone }: { notice: string; onDone: (user: SignedIn) => void }) {
  const [server, setServer] = useState(localStorage.getItem(SERVER_KEY) ?? "http://127.0.0.1:8080");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function submit(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setError("");
    const base = server.trim().replace(/\/+$/, "");
    try {
      const login = await api<{ token: string; user: { full_name: string } }>(
        { server: base },
        "POST",
        "/auth/login",
        { username, password, workstation: "desktop" },
      );
      const me = await api<{ properties: Property[] }>(
        { server: base, token: login.token },
        "GET",
        "/auth/me",
      );
      if (me.properties.length === 0) throw new Error("Akun ini belum punya akses ke hotel mana pun.");
      localStorage.setItem(SERVER_KEY, base);
      onDone({ server: base, token: login.token, fullName: login.user.full_name, properties: me.properties });
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setBusy(false);
    }
  }

  return (
    <main className="login">
      <h1>AMS Hotelier</h1>
      {notice && <p className="error" role="alert">{notice}</p>}
      {error && <p className="error" role="alert">{error}</p>}
      <form onSubmit={submit}>
        <label>
          <span>Alamat server</span>
          <input name="server" type="url" required value={server} onChange={(e) => setServer(e.target.value)} />
        </label>
        <label>
          <span>Username</span>
          <input name="username" required autoFocus autoComplete="username" value={username} onChange={(e) => setUsername(e.target.value)} />
        </label>
        <label>
          <span>Password</span>
          <input name="password" type="password" required autoComplete="current-password" value={password} onChange={(e) => setPassword(e.target.value)} />
        </label>
        <button type="submit" disabled={busy}>{busy ? "Masuk..." : "Masuk"}</button>
      </form>
    </main>
  );
}

function useOnline(server: string) {
  const [online, setOnline] = useState(true);
  useEffect(() => {
    let stopped = false;
    const check = () =>
      api({ server }, "GET", "/health").then(
        () => !stopped && setOnline(true),
        () => !stopped && setOnline(false),
      );
    void check();
    const timer = setInterval(check, 5000);
    return () => {
      stopped = true;
      clearInterval(timer);
    };
  }, [server]);
  return online;
}

function Shell({ user, onSignOut }: { user: SignedIn; onSignOut: (notice: string) => void }) {
  const [propertyId, setPropertyId] = useState(user.properties[0].id);
  const [path, setPath] = useState(resources[0].path);
  const online = useOnline(user.server);
  const property = user.properties.find((p) => p.id === propertyId) ?? user.properties[0];
  const visible = resources.filter((r) => property.permissions.includes(r.read));
  const resource = visible.find((r) => r.path === path) ?? visible[0];

  // A new object only when the property changes, so screens do not reload on every render.
  const [session, setSession] = useState<Session>({ server: user.server, token: user.token, propertyId });
  if (session.propertyId !== propertyId) setSession({ ...session, propertyId });

  const expired = useCallback(() => onSignOut("Session habis. Silakan masuk lagi."), [onSignOut]);

  async function logout() {
    try {
      await api(session, "POST", "/auth/logout");
      onSignOut("");
    } catch (e) {
      // Be honest: without the server, the session stays valid until it expires.
      onSignOut(`Keluar di komputer ini, tetapi server belum menutup session: ${(e as Error).message}`);
    }
  }

  return (
    <div className="shell">
      <nav>
        <strong>AMS Hotelier</strong>
        {visible.map((r) => (
          <button key={r.path} className={path !== PASSWORD && r === resource ? "current" : ""} onClick={() => setPath(r.path)}>
            {r.title}
          </button>
        ))}
        <div className="who">
          {user.properties.length > 1 ? (
            <select value={propertyId} onChange={(e) => setPropertyId(e.target.value)}>
              {user.properties.map((p) => (
                <option key={p.id} value={p.id}>{p.name}</option>
              ))}
            </select>
          ) : (
            <span>{property.name}</span>
          )}
          <span>{user.fullName}</span>
          <span className={online ? "online" : "offline"}>
            {online ? "Server terhubung" : "Server terputus"}
          </span>
          <button className={path === PASSWORD ? "current" : ""} onClick={() => setPath(PASSWORD)}>Ganti password</button>
          <button onClick={() => void logout()}>Keluar</button>
        </div>
      </nav>
      <main>
        {!online && (
          <p className="error" role="alert">
            Server tidak dapat dijangkau. Data yang tampil mungkin sudah lama dan perubahan dinonaktifkan.
          </p>
        )}
        {path === PASSWORD ? (
          <Password session={session} online={online} onExpired={expired} />
        ) : resource ? (
          <Master
            key={`${propertyId}${resource.path}`}
            resource={resource}
            session={session}
            canWrite={property.permissions.includes(resource.write)}
            online={online}
            onExpired={expired}
          />
        ) : (
          <p>Anda belum punya akses ke menu apa pun.</p>
        )}
      </main>
    </div>
  );
}

function App() {
  // The token lives in memory only, so closing the app signs out this computer.
  const [user, setUser] = useState<SignedIn | null>(null);
  const [notice, setNotice] = useState("");

  const signOut = useCallback((message: string) => {
    setNotice(message);
    setUser(null);
  }, []);

  if (!user) return <Login notice={notice} onDone={(next) => { setNotice(""); setUser(next); }} />;
  return <Shell user={user} onSignOut={signOut} />;
}

export default App;
