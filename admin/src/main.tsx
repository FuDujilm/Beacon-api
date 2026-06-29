import { StrictMode, useEffect, useMemo, useState } from "react";
import { createRoot } from "react-dom/client";
import {
  Clock3,
  Database,
  FileCheck2,
  LogOut,
  RefreshCw,
  Search,
  ShieldCheck,
  Trash2
} from "lucide-react";
import "./styles.css";

if (window.location.pathname === "/" && !parsePublicQslRoute() && !parsePublicQsoRoute()) {
  window.location.replace("/admin/");
}

type FeedItem = {
  id: string;
  content_type: string;
  title: string;
  province: string | null;
  city: string | null;
  summary: string | null;
  source_id: string | null;
  source_name: string;
  source_url: string;
  exam_level: string | null;
  is_expired: boolean;
  tags: string[];
  published_at: string | null;
  fetched_at: string;
};

type ApiResponse<T> = {
  code: number;
  message: string;
  data: T;
};

type PageData<T> = {
  items: T[];
  total: number;
  page: number;
  page_size: number;
};

type ExamSourceItem = {
  id: string;
  name: string;
  url: string;
  source_type: string;
  content_type: string;
  province: string | null;
  city: string | null;
  organization: string | null;
  enabled: boolean;
  parser_key: string;
  last_synced_at: string | null;
  last_error: string | null;
};

type SyncResult = {
  source_id: string;
  fetched_count: number;
  inserted_count: number;
  updated_count: number;
  ignored_count: number;
};

type AdminEventItem = {
  id: string;
  content_type: string;
  title: string;
  province: string | null;
  city: string | null;
  summary: string | null;
  source_id: string | null;
  source_name: string;
  source_url: string;
  exam_level: string | null;
  is_expired: boolean;
  review_status: string;
  confidence: number;
  tags: string[];
  published_at: string | null;
  fetched_at: string;
  updated_at: string;
};

type LlmSettings = {
  api_base_url: string;
  model: string;
  api_key_configured: boolean;
};

type TestLlmResult = {
  success: boolean;
  message: string;
  content_type: string | null;
  summary: string | null;
};

type AdminAuthConfig = {
  oauth_base_url: string;
  client_id: string;
  redirect_uri: string | null;
  scopes: string[];
  min_security_level: number;
};

type AdminUser = {
  sub: string;
  email: string | null;
  name: string | null;
  avatar_url: string | null;
  picture: string | null;
  security_level: number;
};

type AdminTokenExchange = {
  access_token: string;
  token_type: string;
  expires_in: number | null;
  user: AdminUser;
};

type QslRoute = {
  linkType: "static" | "dynamic";
  token: string;
  apiBaseUrl: string | null;
  invalidReason?: string;
};

type QsoRoute = {
  token: string;
  apiBaseUrl: string | null;
  invalidReason?: string;
};

type QslPublicQsoItem = {
  id: string;
  date_time: string;
  callsign: string;
  station_callsign: string | null;
  band: string;
  mode: string;
  frequency: string;
  sat_name: string | null;
  prop_mode: string | null;
  qso_confirm_status: string;
  qsl_status: string;
};

type QslPublicPageData = {
  link_type: string;
  verifier_required: boolean;
  items: QslPublicQsoItem[];
};

type QsoConfirmPublicPageData = {
  token: string;
  qso: QslPublicQsoItem;
};

const contentTypes = [
  { value: "", label: "全部" },
  { value: "exam_info", label: "考试资讯" },
  { value: "license_renewal", label: "换发证通知" },
  { value: "policy", label: "政策公告" },
  { value: "activity", label: "活动通知" },
  { value: "other", label: "其他" }
];

const adminTokenStorageKey = "beacon_admin_access_token";
const adminStateStorageKey = "beacon_admin_oauth_state";

type ViewKey = "feed" | "sources" | "review" | "llm" | "audit";

function Root() {
  const publicQslRoute = parsePublicQslRoute();
  const publicQsoRoute = parsePublicQsoRoute();

  if (publicQslRoute) {
    return <PublicQslPage route={publicQslRoute} />;
  }
  if (publicQsoRoute) {
    return <PublicQsoConfirmPage route={publicQsoRoute} />;
  }

  return <App />;
}

function App() {
  const [view, setView] = useState<ViewKey>("feed");
  const [authConfig, setAuthConfig] = useState<AdminAuthConfig | null>(null);
  const [adminUser, setAdminUser] = useState<AdminUser | null>(null);
  const [authLoading, setAuthLoading] = useState(true);
  const [authError, setAuthError] = useState<string | null>(null);

  const navItems: Array<{ key: ViewKey; label: string }> = [
    { key: "feed", label: "资讯流" },
    { key: "sources", label: "来源配置" },
    { key: "review", label: "审核队列" },
    { key: "llm", label: "LLM 配置" },
    { key: "audit", label: "审计日志" }
  ];

  useEffect(() => {
    initializeAdminAuth();
  }, []);

  async function initializeAdminAuth() {
    setAuthLoading(true);
    setAuthError(null);
    try {
      const config = await loadAdminAuthConfig();
      setAuthConfig(config);
      const params = new URLSearchParams(window.location.search);
      if (window.location.pathname.endsWith("/admin/callback") && params.has("code")) {
        await completeOidcLogin(config, params);
        window.history.replaceState({}, document.title, "/admin/");
        return;
      }

      const token = localStorage.getItem(adminTokenStorageKey);
      if (!token) {
        setAdminUser(null);
        return;
      }
      const user = await loadAdminUser();
      setAdminUser(user);
    } catch (err) {
      localStorage.removeItem(adminTokenStorageKey);
      setAdminUser(null);
      setAuthError(err instanceof Error ? err.message : "管理端鉴权失败");
    } finally {
      setAuthLoading(false);
    }
  }

  async function completeOidcLogin(config: AdminAuthConfig, params: URLSearchParams) {
    const code = params.get("code") ?? "";
    const state = params.get("state") ?? "";
    const expectedState = sessionStorage.getItem(adminStateStorageKey) ?? "";
    sessionStorage.removeItem(adminStateStorageKey);
    if (!code || !state || state !== expectedState) {
      throw new Error("OpenOIDC 回调状态无效，请重新登录");
    }

    const response = await fetch("/api/v1/admin/auth/exchange", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        code,
        redirect_uri: adminRedirectUri(config)
      })
    });
    const payload = (await response.json()) as ApiResponse<AdminTokenExchange>;
    if (!response.ok || payload.code !== 0) {
      throw new Error(payload.message || "OpenOIDC 登录失败");
    }
    localStorage.setItem(adminTokenStorageKey, payload.data.access_token);
    setAdminUser(payload.data.user);
  }

  function startLogin() {
    if (!authConfig) return;
    const state = randomState();
    sessionStorage.setItem(adminStateStorageKey, state);
    const authorizeUrl = new URL(`${authConfig.oauth_base_url}/oauth2/authorize`);
    authorizeUrl.searchParams.set("client_id", authConfig.client_id);
    authorizeUrl.searchParams.set("redirect_uri", adminRedirectUri(authConfig));
    authorizeUrl.searchParams.set("response_type", "code");
    authorizeUrl.searchParams.set("scope", authConfig.scopes.join(" "));
    authorizeUrl.searchParams.set("state", state);
    window.location.assign(authorizeUrl.toString());
  }

  function logout() {
    localStorage.removeItem(adminTokenStorageKey);
    setAdminUser(null);
  }

  if (authLoading) {
    return <AuthShell title="正在检查登录状态" description="正在连接 OpenOIDC..." />;
  }

  if (!adminUser) {
    return (
      <AuthShell
        title="Beacon Admin"
        description={`进入管理后台需要 OpenOIDC 鉴权，账号信任等级需达到 Lv${
          authConfig?.min_security_level ?? 3
        }。`}
        error={authError}
        actionLabel="使用 OpenOIDC 登录"
        onAction={startLogin}
      />
    );
  }

  return (
    <main className="shell">
      <aside className="sidebar">
        <div className="brand">
          <ShieldCheck size={22} />
          <span>Beacon Admin</span>
        </div>
        <div className="adminProfile">
          <strong>{adminUser.name || adminUser.email || "已登录账号"}</strong>
          <span>{adminUser.email || adminUser.sub}</span>
          <small>信任等级 Lv{adminUser.security_level}</small>
        </div>
        <nav>
          {navItems.map((item) => (
            <button
              key={item.key}
              className={view === item.key ? "active" : ""}
              onClick={() => setView(item.key)}
              type="button"
            >
              {item.label}
            </button>
          ))}
        </nav>
        <button className="logoutButton" onClick={logout} type="button">
          <LogOut size={16} />
          退出登录
        </button>
      </aside>

      {view === "feed" ? <FeedView /> : null}
      {view === "sources" ? <SourcesView /> : null}
      {view === "review" ? <ReviewView /> : null}
      {view === "llm" ? <LlmSettingsView /> : null}
      {view === "audit" ? <AuditView /> : null}
    </main>
  );
}

async function loadAdminAuthConfig() {
  const response = await fetch("/api/v1/admin/auth/config");
  const payload = (await response.json()) as ApiResponse<AdminAuthConfig>;
  if (!response.ok || payload.code !== 0) {
    throw new Error(payload.message || "OpenOIDC 配置加载失败");
  }
  return payload.data;
}

async function loadAdminUser() {
  const response = await fetch("/api/v1/admin/auth/me", {
    headers: adminAuthHeaders()
  });
  const payload = (await response.json()) as ApiResponse<AdminUser>;
  if (!response.ok || payload.code !== 0) {
    throw new Error(payload.message || "登录状态不可用");
  }
  return payload.data;
}

function adminAuthHeaders(extra?: Record<string, string>): Record<string, string> {
  return {
    Authorization: `Bearer ${localStorage.getItem(adminTokenStorageKey) ?? ""}`,
    ...(extra ?? {})
  };
}

function adminRedirectUri(config: AdminAuthConfig) {
  return config.redirect_uri || `${window.location.origin}/admin/callback`;
}

function randomState() {
  const bytes = new Uint8Array(16);
  window.crypto.getRandomValues(bytes);
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function parsePublicQslRoute(): QslRoute | null {
  const hash = window.location.hash.replace(/^#/, "");
  const normalized = hash.startsWith("/#") ? hash.slice(2) : hash;
  const route = normalized.startsWith("/") ? normalized : `/${normalized}`;
  const [path, query = ""] = route.split("?");
  const segments = path.split("/").filter(Boolean);
  if (segments[0] !== "qsl") return null;
  const params = new URLSearchParams(query);
  const linkType = segments[1];
  if (linkType !== "static" && linkType !== "dynamic") {
    return {
      linkType: "static",
      token: "",
      apiBaseUrl: params.get("api"),
      invalidReason: "QSL 链接格式不完整，请使用完整的二维码或链接"
    };
  }
  const token = segments[2]?.trim();
  if (!token) {
    return {
      linkType,
      token: "",
      apiBaseUrl: params.get("api"),
      invalidReason: "QSL 链接缺少确认 token，请重新扫描二维码"
    };
  }
  return {
    linkType,
    token,
    apiBaseUrl: params.get("api")
  };
}

function qslApiUrl(route: QslRoute, suffix = "", query?: URLSearchParams) {
  const base = (route.apiBaseUrl || "/api/v1/").replace(/\/+$/, "");
  const cleanSuffix = suffix.replace(/^\/+/, "");
  const url = `${base}/qsl/${route.linkType}/${route.token}${cleanSuffix ? `/${cleanSuffix}` : ""}`;
  const queryText = query?.toString();
  return queryText ? `${url}?${queryText}` : url;
}

function parsePublicQsoRoute(): QsoRoute | null {
  const hash = window.location.hash.replace(/^#/, "");
  const normalized = hash.startsWith("/#") ? hash.slice(2) : hash;
  const route = normalized.startsWith("/") ? normalized : `/${normalized}`;
  const [path, query = ""] = route.split("?");
  const segments = path.split("/").filter(Boolean);
  if (segments[0] !== "qso" || segments[1] !== "confirm") return null;
  const params = new URLSearchParams(query);
  const token = segments[2]?.trim();
  if (!token) {
    return {
      token: "",
      apiBaseUrl: params.get("api"),
      invalidReason: "QSO 确认链接缺少 token，请使用完整链接"
    };
  }
  return {
    token,
    apiBaseUrl: params.get("api")
  };
}

function qsoConfirmApiUrl(route: QsoRoute, suffix = "") {
  const base = (route.apiBaseUrl || "/api/v1/").replace(/\/+$/, "");
  const cleanSuffix = suffix.replace(/^\/+/, "");
  return `${base}/qso-confirmations/${route.token}${cleanSuffix ? `/${cleanSuffix}` : ""}`;
}

function PublicQslPage({ route }: { route: QslRoute }) {
  const [verifierCode, setVerifierCode] = useState("");
  const [confirmerCallsign, setConfirmerCallsign] = useState("");
  const [note, setNote] = useState("");
  const [data, setData] = useState<QslPublicPageData | null>(null);
  const [loading, setLoading] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [receiptDone, setReceiptDone] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    if (route.invalidReason) {
      setData(null);
      setError(route.invalidReason);
      return;
    }
    setLoading(true);
    setError(null);
    if (!receiptDone) setMessage(null);
    try {
      const params = new URLSearchParams();
      if (verifierCode.trim()) params.set("verifier_code", verifierCode.trim());
      const response = await fetch(qslApiUrl(route, "", params));
      const payload = (await response.json()) as ApiResponse<QslPublicPageData>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "QSL 链接加载失败");
      }
      setData(payload.data);
      setReceiptDone(payload.data.items.some((item) => item.qsl_status === "received"));
    } catch (err) {
      setError(err instanceof Error ? friendlyQslError(err.message) : "QSL 链接加载失败");
    } finally {
      setLoading(false);
    }
  }

  async function confirmReceipt() {
    if (!data || data.items.length === 0) return;
    const callsign = confirmerCallsign.trim().toUpperCase();
    if (!callsign) {
      setError("请输入自己的呼号后再确认收妥");
      return;
    }
    setConfirming(true);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch(qslApiUrl(route, "receipt"), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          qso_ids: data.items.map((item) => item.id),
          verifier_code: verifierCode.trim() || null,
          confirmer_callsign: callsign,
          note: note.trim() || null
        })
      });
      const payload = (await response.json()) as ApiResponse<{ confirmed: number }>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "确认失败");
      }
      setReceiptDone(true);
      setData({
        ...data,
        items: data.items.map((item) => ({ ...item, qsl_status: "received" }))
      });
      setMessage(
        payload.data.confirmed > 0
          ? `已记录 ${payload.data.confirmed} 条 QSL 卡片收妥`
          : "该 QSL 卡片此前已经收妥，无需重复提交"
      );
    } catch (err) {
      setError(err instanceof Error ? friendlyQslError(err.message) : "确认失败");
    } finally {
      setConfirming(false);
    }
  }

  useEffect(() => {
    load();
  }, [route.linkType, route.token, route.apiBaseUrl]);

  const needsVerifier = data?.verifier_required === true;
  const senderCallsign = data?.items.find((item) => item.station_callsign)?.station_callsign ?? "未填写";

  return (
    <main className="publicShell">
      <section className="publicPanel">
        <div className="authBrand">
          <ShieldCheck size={28} />
          <span>Beacon QSL</span>
        </div>
        <h1>QSL 收妥确认</h1>
        <p>
          {route.linkType === "dynamic" ? "动态 QSL 链接" : "静态 QSL 链接"}
          ，这是 QSL 卡片收妥登记，不等同于 QSO 通联确认。
        </p>

        {data && data.items.length > 0 ? (
          <section className="qslSender">
            <span>发出 QSL 方呼号</span>
            <strong>{senderCallsign}</strong>
          </section>
        ) : null}

        {needsVerifier ? (
          <section className="qslVerifier">
            <label>
              动态验证码
              <input
                value={verifierCode}
                onChange={(event) => setVerifierCode(event.target.value)}
                placeholder="请输入对方提供的验证码"
              />
            </label>
            <button className="textButton" onClick={load} disabled={loading} type="button">
              验证
            </button>
          </section>
        ) : null}

        {message ? <div className="notice">{message}</div> : null}
        {error ? <div className="error">{error}</div> : null}

        {loading ? <div className="emptyState">加载中...</div> : null}

        {!loading && data && data.items.length === 0 ? (
          <div className="emptyState">
            <strong>{needsVerifier ? "请输入验证码查看待确认通联" : "暂无待确认通联"}</strong>
            <span>如果链接已确认或已失效，请联系对方重新生成。</span>
          </div>
        ) : null}

        {!loading && receiptDone ? (
          <div className="qslDone">
            <strong>QSL 卡片已标记收妥</strong>
            <span>该操作只更新发出方日志里的 QSL 收妥状态；QSO 通联确认需要通过独立的 QSO 确认流程完成。</span>
          </div>
        ) : null}

        {!loading && data && data.items.length > 0 ? (
          <>
            <div className="qslList">
              {data.items.map((item) => (
                <article className="qslCard" key={item.id}>
                  <div>
                    <strong>QSL 卡片记录</strong>
                    <span>{new Date(item.date_time).toLocaleString()}</span>
                  </div>
                  <small>
                    发出方 {item.station_callsign || "未填写"} / QSO{" "}
                    {item.qso_confirm_status === "confirmed" ? "已确认" : "未确认"} / QSL{" "}
                    {item.qsl_status === "received" ? "已收妥" : "待收妥"}
                  </small>
                  <div className="tagList">
                    {item.band ? <span className="tagPill">{item.band}</span> : null}
                    {item.mode ? <span className="tagPill">{item.mode}</span> : null}
                    {item.frequency ? <span className="tagPill">{item.frequency}</span> : null}
                    {item.prop_mode ? <span className="tagPill">{item.prop_mode}</span> : null}
                    {item.sat_name ? <span className="tagPill">{item.sat_name}</span> : null}
                  </div>
                </article>
              ))}
            </div>
            {!receiptDone ? <section className="formPanel qslForm">
              <label>
                我的呼号（收妥方）
                <input
                  value={confirmerCallsign}
                  onChange={(event) => setConfirmerCallsign(event.target.value.toUpperCase())}
                  placeholder="例如 BA4QBQ"
                />
              </label>
              <label>
                备注（可选）
                <input value={note} onChange={(event) => setNote(event.target.value)} />
              </label>
              <button
                className="primaryButton"
                onClick={confirmReceipt}
                disabled={confirming || !confirmerCallsign.trim()}
                type="button"
              >
                {confirming ? "提交中..." : `登记 ${data.items.length} 条 QSL 卡片收妥`}
              </button>
            </section> : null}
          </>
        ) : null}
      </section>
    </main>
  );
}

function friendlyQslError(message: string) {
  if (message.includes("验证码")) return "验证码不正确或已过期，请联系对方重新生成";
  if (message.includes("不存在") || message.includes("404")) return "QSL 链接不存在或已失效";
  return message;
}

function PublicQsoConfirmPage({ route }: { route: QsoRoute }) {
  const [confirmerCallsign, setConfirmerCallsign] = useState("");
  const [note, setNote] = useState("");
  const [data, setData] = useState<QsoConfirmPublicPageData | null>(null);
  const [loading, setLoading] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [confirmed, setConfirmed] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    if (route.invalidReason) {
      setError(route.invalidReason);
      setData(null);
      return;
    }
    setLoading(true);
    setError(null);
    try {
      const response = await fetch(qsoConfirmApiUrl(route));
      const payload = (await response.json()) as ApiResponse<QsoConfirmPublicPageData>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "QSO 确认链接加载失败");
      }
      setData(payload.data);
      setConfirmerCallsign(payload.data.qso.callsign || "");
    } catch (err) {
      const text = err instanceof Error ? err.message : "QSO 确认链接加载失败";
      setError(text.includes("不存在") || text.includes("404") ? "QSO 确认链接不存在或已失效" : text);
    } finally {
      setLoading(false);
    }
  }

  async function confirmQso() {
    const callsign = confirmerCallsign.trim().toUpperCase();
    if (!callsign) {
      setError("请输入自己的呼号后再确认");
      return;
    }
    setConfirming(true);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch(qsoConfirmApiUrl(route, "confirm"), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          confirmer_callsign: callsign,
          note: note.trim() || null
        })
      });
      const payload = (await response.json()) as ApiResponse<{ confirmed: boolean }>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "确认失败");
      }
      setConfirmed(true);
      setMessage("QSO 通联已确认");
    } catch (err) {
      setError(err instanceof Error ? err.message : "确认失败");
    } finally {
      setConfirming(false);
    }
  }

  useEffect(() => {
    load();
  }, [route.token, route.apiBaseUrl]);

  const qso = data?.qso;

  return (
    <main className="publicShell">
      <section className="publicPanel">
        <div className="authBrand">
          <ShieldCheck size={28} />
          <span>Beacon QSO</span>
        </div>
        <h1>QSO 通联确认</h1>
        <p>请核对时间、频段、频率和模式。确认后，发起方日志会标记为 QSO 已确认。</p>

        {message ? <div className="notice">{message}</div> : null}
        {error ? <div className="error">{error}</div> : null}
        {loading ? <div className="emptyState">加载中...</div> : null}

        {!loading && qso ? (
          <>
            <article className="qslCard">
              <div>
                <strong>通联记录</strong>
                <span>{new Date(qso.date_time).toLocaleString()}</span>
              </div>
              <small>发起方 {qso.station_callsign || "未填写"} / 对方 {qso.callsign}</small>
              <div className="tagList">
                {qso.band ? <span className="tagPill">{qso.band}</span> : null}
                {qso.mode ? <span className="tagPill">{qso.mode}</span> : null}
                {qso.frequency ? <span className="tagPill">{qso.frequency}</span> : null}
                {qso.prop_mode ? <span className="tagPill">{qso.prop_mode}</span> : null}
                {qso.sat_name ? <span className="tagPill">{qso.sat_name}</span> : null}
              </div>
            </article>
            {!confirmed ? (
              <section className="formPanel qslForm">
                <label>
                  我的呼号
                  <input
                    value={confirmerCallsign}
                    onChange={(event) => setConfirmerCallsign(event.target.value.toUpperCase())}
                    placeholder="例如 BA4QBQ"
                  />
                </label>
                <label>
                  备注（可选）
                  <input value={note} onChange={(event) => setNote(event.target.value)} />
                </label>
                <button
                  className="primaryButton"
                  onClick={confirmQso}
                  disabled={confirming || !confirmerCallsign.trim()}
                  type="button"
                >
                  {confirming ? "确认中..." : "确认 QSO 通联"}
                </button>
              </section>
            ) : null}
          </>
        ) : null}
      </section>
    </main>
  );
}

function FeedView() {
  const [type, setType] = useState("");
  const [province, setProvince] = useState("");
  const [sourceId, setSourceId] = useState("");
  const [examLevel, setExamLevel] = useState("");
  const [tag, setTag] = useState("");
  const [keyword, setKeyword] = useState("");
  const [sources, setSources] = useState<ExamSourceItem[]>([]);
  const [items, setItems] = useState<FeedItem[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [deletingId, setDeletingId] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const query = useMemo(() => {
    const params = new URLSearchParams({ page: "1", page_size: "20" });
    if (type) params.set("type", type);
    if (province.trim()) params.set("province", province.trim());
    if (sourceId) params.set("source_id", sourceId);
    if (examLevel) params.set("exam_level", examLevel);
    if (tag.trim()) params.set("tag", tag.trim());
    if (keyword.trim()) params.set("q", keyword.trim());
    return params.toString();
  }, [type, province, sourceId, examLevel, tag, keyword]);

  async function loadFeed() {
    setLoading(true);
    setError(null);

    try {
      const response = await fetch(`/api/v1/discovery/feed?${query}`);
      const payload = (await response.json()) as ApiResponse<PageData<FeedItem>>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "加载失败");
      }
      setItems(payload.data.items);
      setTotal(payload.data.total);
    } catch (err) {
      setError(err instanceof Error ? err.message : "加载失败");
    } finally {
      setLoading(false);
    }
  }

  async function loadSourcesForFilter() {
    try {
      const response = await fetch("/api/v1/admin/discovery/exam-sources", {
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<ExamSourceItem[]>;
      if (response.ok && payload.code === 0) {
        setSources(payload.data);
      }
    } catch {
      setSources([]);
    }
  }

  async function deleteFeedItem(item: FeedItem) {
    if (!window.confirm(`确定删除「${item.title}」吗？删除后不会出现在资讯流和审核队列。`)) {
      return;
    }

    setDeletingId(item.id);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch(`/api/v1/admin/discovery/events/${item.id}`, {
        method: "DELETE",
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<null>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "删除失败");
      }
      setMessage(`${item.title} 已删除`);
      await loadFeed();
    } catch (err) {
      setError(err instanceof Error ? err.message : "删除失败");
    } finally {
      setDeletingId(null);
    }
  }

  useEffect(() => {
    loadFeed();
  }, [query]);

  useEffect(() => {
    loadSourcesForFilter();
  }, []);

  return (
    <section className="workspace">
      <header className="topbar">
        <div>
          <h1>发现资讯流</h1>
          <p>按资讯类型和地区查看已审核发布的无线电相关资讯。</p>
        </div>
        <button className="iconButton" onClick={loadFeed} disabled={loading} title="刷新">
          <RefreshCw size={18} />
        </button>
      </header>

      <section className="toolbar">
        <label>
          类型
          <select value={type} onChange={(event) => setType(event.target.value)}>
            {contentTypes.map((item) => (
              <option key={item.value} value={item.value}>
                {item.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          地区
          <input
            value={province}
            onChange={(event) => setProvince(event.target.value)}
            placeholder="四川省 / 北京市"
          />
        </label>
        <label>
          发布源
          <select value={sourceId} onChange={(event) => setSourceId(event.target.value)}>
            <option value="">全部来源</option>
            {sources.map((source) => (
              <option key={source.id} value={source.id}>
                {source.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          考试类别
          <select value={examLevel} onChange={(event) => setExamLevel(event.target.value)}>
            <option value="">全部类别</option>
            <option value="A">A 类</option>
            <option value="B">B 类</option>
            <option value="C">C 类</option>
          </select>
        </label>
        <label>
          标签
          <input
            value={tag}
            onChange={(event) => setTag(event.target.value)}
            placeholder="CRAC / 重庆市 / 考试资讯"
          />
        </label>
        <label className="search">
          关键词
          <span>
            <Search size={16} />
            <input
              value={keyword}
              onChange={(event) => setKeyword(event.target.value)}
              placeholder="标题或摘要"
            />
          </span>
        </label>
      </section>

      {message ? <div className="notice">{message}</div> : null}
      {error ? <div className="error">{error}</div> : null}

      <section className="summary">
        <strong>{total}</strong>
        <span>条已发布资讯</span>
      </section>

      <div className="tableWrap">
        <table>
          <thead>
            <tr>
              <th>标题</th>
              <th>类型</th>
              <th>标签</th>
              <th>地区</th>
              <th>来源</th>
              <th>抓取时间</th>
              <th>操作</th>
            </tr>
          </thead>
          <tbody>
            {loading ? (
              <tr>
                <td colSpan={7}>加载中...</td>
              </tr>
            ) : items.length === 0 ? (
              <tr>
                <td colSpan={7}>暂无数据</td>
              </tr>
            ) : (
              items.map((item) => (
                <tr key={item.id}>
                  <td>
                    <a href={item.source_url} target="_blank" rel="noreferrer">
                      {item.title}
                    </a>
                    {item.summary ? <small>{item.summary}</small> : null}
                  </td>
                  <td>
                    {contentTypes.find((entry) => entry.value === item.content_type)?.label ??
                      item.content_type}
                  </td>
                  <td>
                    <TagList tags={item.tags} />
                  </td>
                  <td>{[item.province, item.city].filter(Boolean).join(" / ") || "全国"}</td>
                  <td>{item.source_name}</td>
                  <td>{new Date(item.fetched_at).toLocaleString()}</td>
                  <td>
                    <button
                      className="iconButton danger"
                      onClick={() => deleteFeedItem(item)}
                      disabled={deletingId === item.id}
                      title="删除"
                      type="button"
                    >
                      <Trash2 size={16} />
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function TagList({ tags }: { tags: string[] }) {
  if (!tags.length) {
    return <span className="emptyText">-</span>;
  }

  return (
    <div className="tagList">
      {tags.map((tag) => (
        <span className="tagPill" key={tag}>
          {tag}
        </span>
      ))}
    </div>
  );
}

function SourcesView() {
  const [sources, setSources] = useState<ExamSourceItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [syncingId, setSyncingId] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function loadSources() {
    setLoading(true);
    setError(null);
    try {
      const response = await fetch("/api/v1/admin/discovery/exam-sources", {
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<ExamSourceItem[]>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "来源加载失败");
      }
      setSources(payload.data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "来源加载失败");
    } finally {
      setLoading(false);
    }
  }

  async function syncSource(source: ExamSourceItem) {
    setSyncingId(source.id);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch(`/api/v1/admin/discovery/exam-sources/${source.id}/sync`, {
        method: "POST",
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<SyncResult>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "同步失败");
      }
      setMessage(
        `${source.name} 同步完成：抓取 ${payload.data.fetched_count}，新增 ${payload.data.inserted_count}，忽略 ${payload.data.ignored_count}`
      );
      await loadSources();
    } catch (err) {
      setError(err instanceof Error ? err.message : "同步失败");
    } finally {
      setSyncingId(null);
    }
  }

  useEffect(() => {
    loadSources();
  }, []);

  return (
    <section className="workspace">
      <header className="topbar">
        <div>
          <h1>来源配置</h1>
          <p>查看当前已接入的资讯来源和解析类型。</p>
        </div>
        <button className="iconButton" onClick={loadSources} disabled={loading} title="刷新">
          <RefreshCw size={18} />
        </button>
      </header>

      <div className="metricGrid">
        <Metric icon={<Database size={18} />} label="已配置来源" value={sources.length.toString()} />
        <Metric icon={<Clock3 size={18} />} label="同步能力" value="可手动触发" />
        <Metric icon={<FileCheck2 size={18} />} label="发布策略" value="审核后发布" />
      </div>

      {message ? <div className="notice">{message}</div> : null}
      {error ? <div className="error">{error}</div> : null}

      <div className="tableWrap">
        <table>
          <thead>
            <tr>
              <th>名称</th>
              <th>资讯类型</th>
              <th>地区</th>
              <th>请求方式</th>
              <th>状态</th>
              <th>上次同步</th>
              <th>操作</th>
            </tr>
          </thead>
          <tbody>
            {loading ? (
              <tr>
                <td colSpan={7}>加载中...</td>
              </tr>
            ) : sources.length === 0 ? (
              <tr>
                <td colSpan={7}>暂无来源</td>
              </tr>
            ) : (
              sources.map((source) => (
                <tr key={source.id}>
                  <td>
                    {source.name}
                    {source.last_error ? <small>{source.last_error}</small> : null}
                  </td>
                  <td>{contentTypes.find((item) => item.value === source.content_type)?.label ?? source.content_type}</td>
                  <td>{[source.province, source.city].filter(Boolean).join(" / ") || "全国"}</td>
                  <td>{source.source_type.toUpperCase()}</td>
                  <td>
                    <span className={source.enabled ? "badge" : "badge muted"}>
                      {source.enabled ? "启用" : "禁用"}
                    </span>
                  </td>
                  <td>
                    {source.last_synced_at ? new Date(source.last_synced_at).toLocaleString() : "未同步"}
                  </td>
                  <td>
                    <button
                      className="textButton"
                      onClick={() => syncSource(source)}
                      disabled={!source.enabled || syncingId === source.id}
                      type="button"
                    >
                      {syncingId === source.id ? "同步中..." : "同步"}
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function ReviewView() {
  const [status, setStatus] = useState("pending");
  const [tag, setTag] = useState("");
  const [events, setEvents] = useState<AdminEventItem[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [reviewingId, setReviewingId] = useState<string | null>(null);
  const [deletingId, setDeletingId] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function loadEvents() {
    setLoading(true);
    setError(null);
    try {
      const params = new URLSearchParams({
        review_status: status,
        page: "1",
        page_size: "50"
      });
      if (tag.trim()) params.set("tag", tag.trim());
      const response = await fetch(`/api/v1/admin/discovery/events?${params.toString()}`, {
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<PageData<AdminEventItem>>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "资讯加载失败");
      }
      setEvents(payload.data.items);
      setTotal(payload.data.total);
    } catch (err) {
      setError(err instanceof Error ? err.message : "资讯加载失败");
    } finally {
      setLoading(false);
    }
  }

  async function reviewEvent(id: string, reviewStatus: "approved" | "rejected") {
    setReviewingId(id);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch(`/api/v1/admin/discovery/events/${id}/review`, {
        method: "PATCH",
        headers: {
          ...adminAuthHeaders(),
          "Content-Type": "application/json"
        },
        body: JSON.stringify({ review_status: reviewStatus })
      });
      const payload = (await response.json()) as ApiResponse<AdminEventItem>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "审核失败");
      }
      setMessage(`${payload.data.title} 已${reviewStatus === "approved" ? "发布" : "驳回"}`);
      await loadEvents();
    } catch (err) {
      setError(err instanceof Error ? err.message : "审核失败");
    } finally {
      setReviewingId(null);
    }
  }

  async function deleteEvent(event: AdminEventItem) {
    if (!window.confirm(`确定删除「${event.title}」吗？删除后不会出现在资讯流和审核队列。`)) {
      return;
    }

    setDeletingId(event.id);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch(`/api/v1/admin/discovery/events/${event.id}`, {
        method: "DELETE",
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<null>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "删除失败");
      }
      setMessage(`${event.title} 已删除`);
      await loadEvents();
    } catch (err) {
      setError(err instanceof Error ? err.message : "删除失败");
    } finally {
      setDeletingId(null);
    }
  }

  useEffect(() => {
    loadEvents();
  }, [status, tag]);

  return (
    <section className="workspace">
      <header className="topbar">
        <div>
          <h1>资讯管理</h1>
          <p>查看同步解析后的资讯，审核通过后才会出现在公共资讯流。</p>
        </div>
        <button className="iconButton" onClick={loadEvents} disabled={loading} title="刷新">
          <RefreshCw size={18} />
        </button>
      </header>

      <section className="toolbar compact">
        <label>
          状态
          <select value={status} onChange={(event) => setStatus(event.target.value)}>
            <option value="pending">待审核</option>
            <option value="approved">已发布</option>
            <option value="rejected">已驳回</option>
          </select>
        </label>
        <label>
          标签
          <input
            value={tag}
            onChange={(event) => setTag(event.target.value)}
            placeholder="CRAC / 重庆市 / 换发证通知"
          />
        </label>
      </section>

      {message ? <div className="notice">{message}</div> : null}
      {error ? <div className="error">{error}</div> : null}

      <section className="summary">
        <strong>{total}</strong>
        <span>{status === "pending" ? "条待审核资讯" : "条资讯"}</span>
      </section>

      <div className="tableWrap">
        <table>
          <thead>
            <tr>
              <th>标题</th>
              <th>类型</th>
              <th>标签</th>
              <th>地区</th>
              <th>来源</th>
              <th>置信度</th>
              <th>状态</th>
              <th>操作</th>
            </tr>
          </thead>
          <tbody>
            {loading ? (
              <tr>
                <td colSpan={8}>加载中...</td>
              </tr>
            ) : events.length === 0 ? (
              <tr>
                <td colSpan={8}>暂无数据</td>
              </tr>
            ) : (
              events.map((event) => (
                <tr key={event.id}>
                  <td>
                    <a href={event.source_url} target="_blank" rel="noreferrer">
                      {event.title}
                    </a>
                    {event.summary ? <small>{event.summary}</small> : null}
                  </td>
                  <td>
                    {contentTypes.find((item) => item.value === event.content_type)?.label ??
                      event.content_type}
                  </td>
                  <td>
                    <TagList tags={event.tags} />
                  </td>
                  <td>{[event.province, event.city].filter(Boolean).join(" / ") || "全国"}</td>
                  <td>{event.source_name}</td>
                  <td>{Math.round(event.confidence * 100)}%</td>
                  <td>
                    <span className={event.review_status === "approved" ? "badge" : "badge muted"}>
                      {event.review_status}
                    </span>
                  </td>
                  <td>
                    <div className="actions">
                      {event.review_status === "pending" ? (
                        <>
                        <button
                          className="textButton"
                          onClick={() => reviewEvent(event.id, "approved")}
                          disabled={reviewingId === event.id || deletingId === event.id}
                          type="button"
                        >
                          通过
                        </button>
                        <button
                          className="textButton danger"
                          onClick={() => reviewEvent(event.id, "rejected")}
                          disabled={reviewingId === event.id || deletingId === event.id}
                          type="button"
                        >
                          驳回
                        </button>
                        </>
                      ) : null}
                      <button
                        className="iconButton danger"
                        onClick={() => deleteEvent(event)}
                        disabled={deletingId === event.id || reviewingId === event.id}
                        title="删除"
                        type="button"
                      >
                        <Trash2 size={16} />
                      </button>
                    </div>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function AuditView() {
  return (
    <PlaceholderView
      title="审计日志"
      description="数据库已有 audit_logs 表，后续接入管理员写操作后在这里展示。"
      rows={["来源同步", "审核发布", "管理员操作"]}
    />
  );
}

function LlmSettingsView() {
  const [apiBaseUrl, setApiBaseUrl] = useState("https://api.openai.com/v1");
  const [model, setModel] = useState("gpt-4.1-mini");
  const [apiKey, setApiKey] = useState("");
  const [apiKeyConfigured, setApiKeyConfigured] = useState(false);
  const [loading, setLoading] = useState(false);
  const [testing, setTesting] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<TestLlmResult | null>(null);

  async function loadSettings() {
    setLoading(true);
    setError(null);
    try {
      const response = await fetch("/api/v1/admin/discovery/settings/llm", {
        headers: adminAuthHeaders()
      });
      const payload = (await response.json()) as ApiResponse<LlmSettings>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "LLM 配置加载失败");
      }
      setApiBaseUrl(payload.data.api_base_url);
      setModel(payload.data.model);
      setApiKeyConfigured(payload.data.api_key_configured);
    } catch (err) {
      setError(err instanceof Error ? err.message : "LLM 配置加载失败");
    } finally {
      setLoading(false);
    }
  }

  async function saveSettings() {
    setLoading(true);
    setError(null);
    setMessage(null);
    try {
      const response = await fetch("/api/v1/admin/discovery/settings/llm", {
        method: "PUT",
        headers: {
          ...adminAuthHeaders(),
          "Content-Type": "application/json"
        },
        body: JSON.stringify({
          api_base_url: apiBaseUrl,
          model,
          api_key: apiKey.trim() || null
        })
      });
      const payload = (await response.json()) as ApiResponse<LlmSettings>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "保存失败");
      }
      setApiKey("");
      setApiKeyConfigured(payload.data.api_key_configured);
      setMessage("LLM 配置已保存");
    } catch (err) {
      setError(err instanceof Error ? err.message : "保存失败");
    } finally {
      setLoading(false);
    }
  }

  async function testSettings() {
    setTesting(true);
    setError(null);
    setMessage(null);
    setTestResult(null);
    try {
      const response = await fetch("/api/v1/admin/discovery/settings/llm/test", {
        method: "POST",
        headers: {
          ...adminAuthHeaders(),
          "Content-Type": "application/json"
        },
        body: JSON.stringify({
          api_base_url: apiBaseUrl,
          model,
          api_key: apiKey.trim() || null
        })
      });
      const payload = (await response.json()) as ApiResponse<TestLlmResult>;
      if (!response.ok || payload.code !== 0) {
        throw new Error(payload.message || "测试失败");
      }
      setTestResult(payload.data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "测试失败");
    } finally {
      setTesting(false);
    }
  }

  useEffect(() => {
    loadSettings();
  }, []);

  return (
    <section className="workspace">
      <header className="topbar">
        <div>
          <h1>LLM 配置</h1>
          <p>配置资讯清洗使用的 OpenAI-compatible 接口，并测试连通性。</p>
        </div>
        <button className="iconButton" onClick={loadSettings} disabled={loading} title="刷新">
          <RefreshCw size={18} />
        </button>
      </header>

      {message ? <div className="notice">{message}</div> : null}
      {error ? <div className="error">{error}</div> : null}

      <section className="formPanel">
        <label>
          API Base URL
          <input value={apiBaseUrl} onChange={(event) => setApiBaseUrl(event.target.value)} />
        </label>
        <label>
          模型
          <input value={model} onChange={(event) => setModel(event.target.value)} />
        </label>
        <label>
          API Key
          <input
            value={apiKey}
            onChange={(event) => setApiKey(event.target.value)}
            placeholder={apiKeyConfigured ? "已配置，留空则保留原值" : "未配置"}
            type="password"
          />
        </label>
        <div className="actions">
          <button className="textButton" onClick={saveSettings} disabled={loading} type="button">
            保存
          </button>
          <button className="textButton" onClick={testSettings} disabled={testing} type="button">
            {testing ? "测试中..." : "测试接口"}
          </button>
        </div>
      </section>

      {testResult ? (
        <section className={testResult.success ? "notice" : "error"}>
          <strong>{testResult.message}</strong>
          {testResult.content_type ? <span> 类型：{testResult.content_type}</span> : null}
          {testResult.summary ? <small>{testResult.summary}</small> : null}
        </section>
      ) : null}
    </section>
  );
}

function Metric({ icon, label, value }: { icon: React.ReactNode; label: string; value: string }) {
  return (
    <div className="metric">
      <span>{icon}</span>
      <div>
        <small>{label}</small>
        <strong>{value}</strong>
      </div>
    </div>
  );
}

function PlaceholderView({
  title,
  description,
  rows
}: {
  title: string;
  description: string;
  rows: string[];
}) {
  return (
    <section className="workspace">
      <header className="topbar">
        <div>
          <h1>{title}</h1>
          <p>{description}</p>
        </div>
      </header>
      <div className="emptyState">
        {rows.map((row) => (
          <div key={row}>
            <strong>{row}</strong>
            <span>接口待接入</span>
          </div>
        ))}
      </div>
    </section>
  );
}

function AuthShell({
  title,
  description,
  error,
  actionLabel,
  onAction
}: {
  title: string;
  description: string;
  error?: string | null;
  actionLabel?: string;
  onAction?: () => void;
}) {
  return (
    <main className="authShell">
      <section className="authPanel">
        <div className="authBrand">
          <ShieldCheck size={28} />
          <span>Beacon Admin</span>
        </div>
        <h1>{title}</h1>
        <p>{description}</p>
        {error ? <div className="error">{error}</div> : null}
        {actionLabel && onAction ? (
          <button className="primaryButton" onClick={onAction} type="button">
            {actionLabel}
          </button>
        ) : null}
      </section>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <Root />
  </StrictMode>
);
