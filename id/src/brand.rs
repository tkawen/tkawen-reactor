//! Brand v3 mark + tokens (mirrored from D:\F\tkawen-brand\).

pub const TKAWEN_MARK: &str = r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="TKAWEN" class="tkw-mark">
  <defs>
    <linearGradient id="pm-back" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="50%" stop-color="#1d4ed8"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient>
    <linearGradient id="pm-mid" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="50%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#1e40af"/></linearGradient>
    <linearGradient id="pm-front" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="50%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient>
    <radialGradient id="pm-shine" cx="24" cy="6" r="11" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#ffffff" stop-opacity="0.34"/><stop offset="100%" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
    <filter id="pm-cast" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur in="SourceAlpha" stdDeviation="0.75"/><feOffset dx="0.4" dy="1.2"/><feComponentTransfer><feFuncA type="linear" slope="0.5"/></feComponentTransfer><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>
  </defs>
  <rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#pm-back)"/>
  <rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#pm-mid)"/>
  <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#pm-front)" filter="url(#pm-cast)"/>
  <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#pm-shine)"/>
</svg>"##;

pub const CSS: &str = r##"
:root{
  --n0:#fff;--n400:#94a3b8;--n500:#64748b;--n600:#475569;
  --n800:#1e293b;--n900:#0f172a;--n950:#020617;
  --b-ink:#1d4ed8;--b-back-1:#3b82f6;--b-back-2:#1d4ed8;--b-back-3:#0c1a3d;
  --b-front-1:#93c5fd;--b-front-2:#60a5fa;--b-front-3:#1e3a8a;
  --bg:#020617;--card:rgba(15,23,42,.72);
  --border:rgba(148,163,184,.14);--border-strong:rgba(96,165,250,.32);
  --text:#f8fafc;--muted:#94a3b8;--dim:#475569;
  --success:#10b981;--success-bg:rgba(16,185,129,.12);
  --error:#ef4444;--error-bg:rgba(239,68,68,.12);
}
*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;min-height:100vh;color:var(--text);
  font-family:'Inter','Cairo',-apple-system,'Segoe UI',system-ui,sans-serif;
  font-feature-settings:"cv11","ss03","cv02";letter-spacing:-.01em;line-height:1.5;
  background:
    radial-gradient(ellipse 80% 60% at 15% -10%,rgba(59,130,246,.14),transparent 55%),
    radial-gradient(ellipse 60% 40% at 95% 100%,rgba(29,78,216,.10),transparent 55%),
    var(--bg);
  -webkit-font-smoothing:antialiased;direction:rtl;text-align:right;
  display:grid;place-items:center;padding:24px}
:lang(en),.lat{font-family:'Inter',sans-serif;direction:ltr;unicode-bidi:embed}
.mono{font-family:'JetBrains Mono','SF Mono',Consolas,monospace}

.card{width:100%;max-width:420px;
  background:linear-gradient(180deg,rgba(15,23,42,.78) 0%,rgba(15,23,42,.55) 100%);
  border:1px solid var(--border);border-radius:18px;padding:36px 30px;
  backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px)}

.brand-block{display:flex;flex-direction:column;align-items:center;gap:14px;margin-bottom:26px;direction:ltr}
.tkw-mark{width:48px;height:48px;display:block}
.brand-wordmark{font-family:'Inter',sans-serif;font-weight:900;font-size:21px;
  letter-spacing:-.05em;color:#fff}
.brand-sub{color:var(--b-front-2);font-size:11px;font-weight:700;letter-spacing:.12em;text-transform:uppercase;margin-top:-2px}

h1{font-family:'Inter','Cairo',sans-serif;margin:0 0 8px;text-align:center;
  font-size:22px;font-weight:900;letter-spacing:-.02em;line-height:1.3;
  background:linear-gradient(180deg,#fff 0%,#cbd5e1 95%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
.lede{color:var(--muted);font-size:13.5px;text-align:center;margin:0 0 22px;line-height:1.6}

label{display:block;font-size:11px;color:var(--muted);margin-bottom:7px;font-weight:600;
  letter-spacing:.05em;text-transform:uppercase;font-family:'Inter',sans-serif;direction:ltr;text-align:right}
input[type=email]{width:100%;padding:13px 16px;font-size:15px;
  background:rgba(2,6,23,.7);border:1px solid var(--border);color:var(--text);
  border-radius:10px;outline:none;font-family:'JetBrains Mono',monospace;
  direction:ltr;text-align:left;transition:border-color .15s,box-shadow .15s}
input[type=email]:focus{border-color:var(--b-back-1);
  background:rgba(2,6,23,.9);box-shadow:0 0 0 3px rgba(59,130,246,.18)}

.cta{width:100%;margin-top:14px;padding:14px;border:0;border-radius:11px;
  background:linear-gradient(135deg,var(--b-back-1) 0%,var(--b-back-2) 100%);
  color:#fff;font-size:14.5px;font-weight:800;cursor:pointer;font-family:inherit;
  letter-spacing:-.01em;transition:transform .15s,box-shadow .18s;
  box-shadow:0 8px 22px -8px rgba(29,78,216,.5)}
.cta:hover{transform:translateY(-1px);box-shadow:0 16px 32px -10px rgba(29,78,216,.7)}

.msg{margin-top:14px;padding:11px 14px;border-radius:8px;font-size:13px;line-height:1.6;text-align:right}
.msg.ok{background:var(--success-bg);border:1px solid rgba(16,185,129,.3);color:#6ee7b7}
.msg.err{background:var(--error-bg);border:1px solid rgba(239,68,68,.3);color:#fda4af}

.foot{margin-top:22px;text-align:center;font-size:11px;color:var(--dim);line-height:1.7}

.apps-grid{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin-top:22px;
  padding-top:22px;border-top:1px solid var(--border)}
.app-icon{padding:11px 8px;background:rgba(2,6,23,.4);border-radius:9px;text-align:center;
  font-size:10.5px;color:var(--muted);font-weight:600;font-family:'Inter',sans-serif;direction:ltr}

.logged-in{text-align:center;padding:18px 0}
.logged-in-h{font-size:14px;font-weight:700;color:var(--success);margin-bottom:6px}
.logged-in-email{font-family:'JetBrains Mono',monospace;font-size:13px;color:var(--muted);
  background:rgba(2,6,23,.5);padding:8px 14px;border-radius:8px;margin-bottom:18px;direction:ltr;display:inline-block}
.logged-in a{display:inline-block;background:var(--error-bg);color:#fda4af;
  padding:9px 18px;border-radius:8px;text-decoration:none;font-size:12.5px;font-weight:600;
  border:1px solid rgba(239,68,68,.25);transition:background .15s}
.logged-in a:hover{background:rgba(239,68,68,.18)}

.verify-result{text-align:center;padding:14px 0}
.verify-icon{width:64px;height:64px;border-radius:50%;display:grid;place-items:center;
  margin:0 auto 16px;font-size:30px;font-weight:900}
.verify-icon.ok{background:var(--success-bg);color:var(--success);border:2px solid rgba(16,185,129,.25)}
.verify-icon.err{background:var(--error-bg);color:var(--error);border:2px solid rgba(239,68,68,.25)}
.verify-email{font-family:'JetBrains Mono',monospace;direction:ltr;color:var(--success);
  background:var(--success-bg);padding:7px 13px;border-radius:7px;display:inline-block;
  font-size:12.5px;margin-bottom:14px}
.verify-back{display:inline-flex;align-items:center;gap:6px;color:var(--b-front-2);text-decoration:none;
  background:rgba(96,165,250,.10);padding:10px 20px;border-radius:9px;font-weight:700;font-size:13px;
  border:1px solid rgba(96,165,250,.22);transition:background .15s}
.verify-back:hover{background:rgba(96,165,250,.18)}
"##;
