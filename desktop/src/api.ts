// Calls the local server. A change counts as saved only when the server says so.

export type Row = Record<string, unknown>;

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

export interface Session {
  server: string;
  token: string;
  propertyId: string;
}

export async function api<T>(
  session: Pick<Session, "server"> & Partial<Session>,
  method: "GET" | "POST" | "PATCH",
  path: string,
  body?: unknown,
): Promise<T> {
  const headers: Record<string, string> = {};
  if (session.token) headers["Authorization"] = `Bearer ${session.token}`;
  if (session.propertyId) headers["X-Property-Id"] = session.propertyId;
  if (body !== undefined) headers["Content-Type"] = "application/json";

  let response: Response;
  try {
    response = await fetch(`${session.server}/api/v1${path}`, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(10_000),
    });
  } catch {
    // For a write, the server may or may not have applied it.
    throw new ApiError(
      0,
      "server_unreachable",
      method === "GET"
        ? "Server tidak dapat dijangkau."
        : "Server tidak merespons. Periksa data sebelum mencoba lagi.",
    );
  }

  const text = await response.text();
  const data = text ? JSON.parse(text) : null;
  if (!response.ok) {
    const detail = data?.details ? ` (${data.details})` : "";
    throw new ApiError(
      response.status,
      data?.code ?? "unknown",
      `${data?.message ?? "Permintaan gagal."}${detail}`,
    );
  }
  return data as T;
}
