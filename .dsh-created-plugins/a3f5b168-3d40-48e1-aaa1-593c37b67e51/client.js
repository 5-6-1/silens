/**
 * Client half of the just-open comparison report.
 *
 * Adds one session tab ("conversation.view") that renders the report page.
 * Everything is static, topic-scoped content: no network, storage or Host IPC.
 */
window.__ModuleLoader__.load({
  id: "@dsh-local/view-a3f5b168-3d40-48e1-aaa1-593c37b67e51",
  factory(require) {
    const React = require("react");
    const h = React.createElement;

    const PAGE_HTML = `<div class="wrap">
<h1>just-open · 实测对比与图标风格稿</h1>
<div class="sub">本机 Windows 11 · 同一批文件 · 冷启动（缓存已热）· 数字为外部观测</div>

<h2>1. 启动与首帧</h2>
<table>
<tr><th>指标</th><th>just-open</th><th>ochrepad 0.5.0</th><th>Zed</th><th>Notepads 1.5.6</th></tr>
<tr><td>程序本体</td><td class="n">18.0 MB</td><td class="n">29.6 MB</td><td class="n">3.2 MB 启动器（安装约 1 GB）</td><td>UWP 包</td></tr>
<tr><td>窗口出现 · 1 MB</td><td class="n">244–451 ms</td><td class="n">1089 ms</td><td class="n">261 ms</td><td class="n">346 ms</td></tr>
<tr><td>窗口出现 · 500 MB</td><td class="n">141–262 ms</td><td class="n">141–226 ms</td><td class="n">133–246 ms</td><td>1 MB 上限</td></tr>
<tr><td>窗口里出现画面 · 500 MB</td><td class="n">328 ms</td><td class="n">302 ms</td><td class="n">294 ms（先画外框）</td><td>—</td></tr>
<tr><td>窗口出现 · 1 GB</td><td class="n">143 ms</td><td>—</td><td class="n">135–231 ms</td><td>—</td></tr>
</table>
<div class="note">四家“窗口出现”都在 130–450 ms 这一档，体感分不出快慢。ochrepad 1 MB 那次 1089 ms 是它顺手扫了文件夹。<b>这张表只能用来排除“谁更慢”的假设，不能当卖点。</b></div>

<h2>2. 内存与搜索</h2>
<table>
<tr><th>项</th><th>just-open</th><th>ochrepad</th><th>Zed</th><th>Notepads</th></tr>
<tr><td>RSS · 1 MB</td><td class="n">228–239 MB</td><td class="n worst">560 MB</td><td class="n">322–377 MB</td><td class="n best">160 MB（不含宿主）</td></tr>
<tr><td>RSS · 500 MB</td><td class="n worst">2010 MB</td><td class="n best">554 MB</td><td class="n">1532 MB</td><td>—</td></tr>
<tr><td>RSS · 1 GB</td><td class="n worst">3780 MB</td><td>—</td><td class="n best">2765 MB</td><td>—</td></tr>
<tr><td>查找 500 MB（我们 <code>--cmd find</code>）</td><td class="n">命中 398 ms / 未命中 1079 ms</td><td>无 CLI 可测</td><td>无 CLI 可测</td><td>—</td></tr>
</table>
<div class="note">ochrepad 对 500 MB 只涨到 554 MB，因为它把大文件交给<b>只读 mmap 视图</b>；我们和 Zed 都把整篇读进 rope（我们 1 GB 3.8 GB，Zed 2.8 GB）。我们那个数字是“大文件自动载入”开着时的结果，关掉只保留映射，500 MB 会回到 ~250 MB 档。</div>

<h2>3. 体验维度（实测 / 文档 / 未验）</h2>
<table>
<tr><th>维度</th><th>just-open</th><th>ochrepad</th><th>Zed</th><th>Notepads</th></tr>
<tr><td>查找替换</td><td>实测：单栏 + 高亮带；替换挤一行</td><td>文档：Ctrl+F、文件夹搜索</td><td>实测：正则/整词/替换全部</td><td>截图：两行卡片 + 计数 + 上下箭头</td></tr>
<tr><td>右键菜单</td><td>实测：8 项纯文字</td><td>文档：完整 + 图标</td><td>实测：完整</td><td>截图：10 项带图标、开关行、快捷键右对齐</td></tr>
<tr><td>Markdown</td><td>实测：单栏渲染，无分栏</td><td>文档：左右分栏、按标题切节</td><td>实测：有</td><td>文档：Alt+P 分栏预览</td></tr>
<tr><td>差异对照</td><td>无</td><td>文档：Compare</td><td>实测：有</td><td>文档：Alt+D 分栏 diff</td></tr>
<tr><td>会话</td><td>实测：标签恢复 + 懒加载（不读文件）+ 5 s 崩溃备份</td><td>文档：会话 + 7 s 备份</td><td>实测：有</td><td>文档：session snapshot、多实例</td></tr>
<tr><td>大文件</td><td>实测：32 MB→只读、可整篇载入；1 GB 可开；500 MB 单行可滚</td><td>文档/实测：256 MB 可配，&gt;1 GB 只读</td><td>实测：整篇载入</td><td>文档：1 MB 上限</td></tr>
<tr><td>编码</td><td>实测：UTF-8/BOM/UTF-16 LE·BE/GBK，有损会写明</td><td>文档：UTF-8 为主</td><td>实测：UTF-8</td><td>文档：UTF-8 + CRLF</td></tr>
</table>

<h2>4. 图标风格稿（24 个 · 1.5 px 描边 · 16 px 网格 · 无填充）</h2>
<div class="grid">
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 4h9l5 5v19H8z"/><path d="M17 4v5h5"/><path d="M16 14v10M11 19h10"/></svg>new</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M3 8h7l3 3h15v16H3z"/></svg>open</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M6 4h12l6 6v21H6z"/><path d="M18 4v6h6"/><path d="M11 22h8"/></svg>save</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M9 13a8 6 0 1 1 2 11"/><path d="M9 7v7h7"/></svg>undo</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M23 13a8 6 0 1 0-2 11"/><path d="M23 7v7h-7"/></svg>redo</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="8" cy="8" r="3.5"/><circle cx="20" cy="8" r="3.5"/><path d="M4 24l8-6 8 6M24 20h6v6"/></svg>cut</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="9" y="7" width="14" height="19" rx="1"/><path d="M12 7V4h8v3"/></svg>copy</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="11" y="9" width="13" height="17" rx="1"/><path d="M7 24V5h11"/></svg>paste</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="5" y="8" width="18" height="18" rx="2"/><path d="M10 8V5h8v3"/><path d="M11 18l3 3 5-6"/></svg>select</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M6 8v16M26 8v16M6 8h20M6 24h20" stroke-dasharray="3 3"/><path d="M16 4v24"/></svg>column</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M10 5v20M16 12v6"/><path d="M10 8l-4 4M10 8l4 4M10 24l-4-4M10 24l4-4"/></svg>goto</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="4" y="6" width="24" height="20" rx="1"/><path d="M4 12h24M9 9h2M14 9h2"/></svg>zoom</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="13" cy="13" r="7"/><path d="M18 18l8 8"/></svg>find</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="11" cy="11" r="6"/><path d="M15 15l6 6M18 6h8M18 12h8M22 4l4 4-4 4"/></svg>replace</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M4 8h24M4 16h18a5 5 0 0 1 0 10h-5"/><path d="M20 23l-4 3 4 3"/></svg>wrap</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M4 8h10M4 15h24M4 22h10"/><path d="M27 4l-4 4 4 4"/></svg>fold</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M4 8h10M4 15h24M4 22h10"/><path d="M23 4l4 4-4 4"/></svg>unfold</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M5 6h9M5 12h9M5 18h9M5 24h9"/><circle cx="21" cy="9" r="2"/><circle cx="21" cy="21" r="2"/><path d="M23 11v8"/></svg>outline</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="14" cy="14" r="9"/><path d="M14 9v5l4 2"/></svg>history</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="16" cy="16" r="9"/><path d="M16 2v5M16 25v5M2 16h5M25 16h5"/></svg>theme</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><rect x="3" y="6" width="22" height="18" rx="2"/><path d="M9 12l4 3-4 3"/><path d="M25 20v6h-6"/></svg>detach</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="currentColor" stroke="none"><circle cx="8" cy="16" r="1.8"/><circle cx="16" cy="16" r="1.8"/><circle cx="24" cy="16" r="1.8"/></svg>more</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M8 8l16 16M24 8L8 24"/></svg>close</div>
<div class="cell"><svg width="26" height="26" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><rect x="3" y="5" width="26" height="18" rx="2"/><path d="M7 11l3 3-3 3M13 17h10"/></svg>terminal</div>
</div>
<div class="note">风格稿不是终稿：先定“1.5 px 描边 + 16 px 网格 + 无填充”，再逐个修形状。实现用 <code>egui::Shape</code> 直接画：零新依赖、随主题换色、任何 DPI 都不糊。</div>

<h2>5. 结论</h2>
<ul>
<li><b>速度没有可炫耀的差距</b>，真正差异在内存与“能开多大”。1 GB 文件 3.8 GB 常驻，是最该修的一项。</li>
<li><b>Notepads 值得抄的是控件</b>：两行查找卡片、图标右键菜单、快捷键右对齐；它的 1 MB 上限说明规模策略不可抄。</li>
<li><b>diff viewer</b> 只做最窄的一种：当前标签 vs 上次保存，两栏只读，超限就提示不比。</li>
<li><b>UI 美感交给你定</b>：<code>ui.conf</code>（颜色/间距/圆角/字号/行高）+ 样式检查器（悬停显示该控件由哪行令牌决定，点一下跳过去、旁边带滑块）。</li>
</ul>
</div>`;

    const NS = "justOpenReport";
    const zh = { "view.report": "对比与设计稿" };
    const en = { "view.report": "Comparison" };
    const ja = { "view.report": "比較デザイン" };
    const de = { "view.report": "Vergleich" };
    const es = { "view.report": "Comparativa" };
    const fr = { "view.report": "Comparatif" };
    const pt = { "view.report": "Comparação" };
    const ru = { "view.report": "Сравнение" };

    const CSS = `
.jo-report {
  box-sizing: border-box;
  height: 100%;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  padding-bottom: calc(var(--dsh-composer-height, 152px) + 8px);
  font-family: inherit;
  color: var(--dsw-alias-label-primary);
  font-size: 12.5px;
  line-height: 1.6;
}
.jo-report__scroll {
  box-sizing: border-box;
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: auto;
}
.jo-report .wrap {
  max-width: 1000px;
  margin: 0 auto;
  padding: 28px 24px 60px;
}
.jo-report h1 {
  font-size: 21px;
  line-height: 1.35;
  margin: 0 0 4px;
  color: var(--dsw-alias-label-primary);
  font-weight: 600;
}
.jo-report .sub {
  color: var(--dsw-alias-label-tertiary);
  font-size: 12.5px;
  margin-bottom: 22px;
}
.jo-report h2 {
  font-size: 14.5px;
  line-height: 1.45;
  margin: 26px 0 8px;
  color: var(--dsw-alias-label-primary);
  font-weight: 600;
}
.jo-report table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}
.jo-report th,
.jo-report td {
  text-align: left;
  padding: 7px 9px;
  border-bottom: 1px solid var(--dsw-alias-border-l2);
  vertical-align: top;
}
.jo-report th {
  background: var(--dsw-alias-bg-layer-2);
  font-weight: 600;
  color: var(--dsw-alias-label-primary);
}
.jo-report td.n {
  font-variant-numeric: tabular-nums;
}
.jo-report .best {
  color: var(--dsw-alias-state-success-primary);
}
.jo-report .worst {
  color: var(--dsw-alias-state-error-primary);
}
.jo-report .note {
  background: var(--dsw-alias-bg-layer-2);
  border-left: 3px solid var(--dsw-alias-brand-primary);
  padding: 9px 13px;
  font-size: 12.5px;
  margin: 10px 0;
  line-height: 1.65;
  color: var(--dsw-alias-label-secondary);
}
.jo-report .note b {
  color: var(--dsw-alias-label-primary);
}
.jo-report ul {
  padding-left: 18px;
  font-size: 12.5px;
  line-height: 1.7;
  margin: 8px 0;
}
.jo-report .grid {
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  gap: 14px;
  margin: 10px 0 4px;
}
.jo-report .cell {
  text-align: center;
  font-size: 10.5px;
  color: var(--dsw-alias-label-tertiary);
}
.jo-report .cell svg {
  display: block;
  margin: 0 auto 4px;
  color: var(--dsw-alias-label-primary);
}
.jo-report code {
  background: var(--dsw-alias-bg-layer-2);
  padding: 1px 4px;
  border-radius: 3px;
  font-size: 11.5px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace;
}
`;

    function JustOpenReport() {
      return h(
        React.Fragment,
        null,
        h("style", { key: "just-open-report-style" }, CSS),
        h("div", {
          key: "just-open-report-page",
          className: "jo-report",
          "data-conversation-composer-overlay": "",
          "data-just-open-report": "",
        },
          h("div", {
            key: "just-open-report-scroll",
            className: "jo-report__scroll",
            dangerouslySetInnerHTML: { __html: PAGE_HTML },
          }),
        ),
      );
    }

    const inject = ["slots", "locale"];

    function apply(ctx) {
      ctx.effect(
        () => ctx.locale.register(NS, { zh, en, ja, de, es, fr, pt, ru }),
        "just-open-report: dictionaries",
      );
      const t = ctx.locale.bind(NS);
      ctx.slots.inject("conversation.view", () =>
        ctx.slots.register(
          {
            name: "conversation.view",
            id: "just-open-report",
            order: 50,
            locale: NS,
            label: () => t("view.report"),
          },
          JustOpenReport,
        ),
      );
    }

    return { inject, apply };
  },
});
