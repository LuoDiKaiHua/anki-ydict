pub const CARD_CSS: &str = r#"<style>
@import url('https://fonts.googleapis.com/css2?family=Poppins:wght@400;500;600;700&display=swap');
.ydc-card{
  --font:'Poppins',-apple-system,BlinkMacSystemFont,'PingFang SC','Microsoft YaHei',Helvetica,Arial,sans-serif;
  --word:#2c3e50;--phon:#7f8c8d;--fg:#34495e;
  --pos-bg:#eaf2f8;--pos-fg:#2980b9;--dot:#bdc3c7;
  --marker-fg:#e67e22;--marker-bd:#f5cba7;--marker-bg:#fef5ec;
  --ex-en:#2c3e50;--ex-zh:#95a5a6;--hl-bg:#fef3c7;--hl-fg:#7a5b00;--rule:#ecf0f1;
  font-family:var(--font);
}
.nightMode .ydc-card,.night_mode .ydc-card{
  --word:#e8eef3;--phon:#9aa7b0;--fg:#c7ced5;
  --pos-bg:rgba(93,173,226,.18);--pos-fg:#7fb8e6;--dot:#5a6570;
  --marker-fg:#f0a45a;--marker-bd:rgba(240,164,90,.5);--marker-bg:rgba(240,164,90,.12);
  --ex-en:#d5dbe0;--ex-zh:#8a949c;--hl-bg:rgba(241,196,15,.30);--hl-fg:#ffe08a;--rule:#3a3f44;
}
.ydc-front{text-align:center;padding:18px 0;}
.ydc-word{font-size:34px;font-weight:700;letter-spacing:.5px;color:var(--word);}
.ydc-phon{color:var(--phon);font-size:15px;margin-top:10px;letter-spacing:.3px;}
.ydc-back{text-align:left;max-width:540px;margin:0 auto;font-size:15px;line-height:1.7;color:var(--fg);}
.ydc-pos{display:inline-block;background:var(--pos-bg);color:var(--pos-fg);border-radius:4px;padding:1px 8px;font-size:13px;vertical-align:1px;}
.ydc-defs{margin:10px 0;}
.ydc-senses{margin-top:5px;padding-left:2px;}
.ydc-sense{display:flex;align-items:baseline;margin:3px 0;}
.ydc-dot{flex:0 0 16px;color:var(--dot);}
.ydc-sense-body{flex:1;}
.ydc-marker{font-size:11px;color:var(--marker-fg);border:1px solid var(--marker-bd);background:var(--marker-bg);border-radius:3px;padding:0 5px;margin-right:6px;}
.ydc-ex{margin:12px 0;}
.ydc-en{color:var(--ex-en);}
.ydc-zh{color:var(--ex-zh);font-size:14px;margin-top:2px;}
.ydc-hl{font-weight:600;background:var(--hl-bg);color:var(--hl-fg);border-radius:3px;padding:0 2px;}
.ydc-rule{border:none;border-top:1px solid var(--rule);margin:16px 0;}
</style>"#;
