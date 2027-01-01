// Talking to the server (server/printshop/src/routes.rs).

/** Every change carries this header, which other sites can't send. */
const HEADERS = { "X-Printshop": "1" };

async function request(path: string, options?: RequestInit) {
  try {
    return await fetch(path, options);
  } catch {
    throw new Error("Can't reach printshop. Check your connection, then try again.");
  }
}

async function answer<T>(response: Response, fallback: string): Promise<T> {
  if (response.status === 401) {
    location.reload(); // signed out, so the server will show the sign-in page
    return new Promise(() => {});
  }
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(body.error || fallback);
  return body;
}

export async function get<T>(path: string): Promise<T> {
  const response = await request(path);
  return answer(response, `Something went wrong (${response.status})`);
}

export async function post<T = unknown>(path: string, body: object = {}): Promise<T> {
  const response = await request(path, {
    method: "POST",
    headers: { ...HEADERS, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  return answer(response, `Something went wrong (${response.status})`);
}

/** Sends a file as it is. */
export async function upload<T>(path: string, file: Blob, fallback: string): Promise<T> {
  const response = await request(path, {
    method: "POST",
    headers: { ...HEADERS, "Content-Type": "application/octet-stream" },
    body: file,
  });
  return answer(response, fallback);
}

export const fileUrl = (path: string) => "/file/" + path.split("/").map(encodeURIComponent).join("/");
export const thumbUrl = (sha: string) => "/thumb/" + sha;

export const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));
