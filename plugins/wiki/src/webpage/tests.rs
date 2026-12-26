use super::{Read, read};
use crate::blocks::{document, key_of};
use crate::markdown::write;
use crate::shape::fault;

fn shown(read: Read) -> String {
    let doc = document(read.blocks);
    assert_eq!(fault(&doc), None);
    write(&doc)
}

#[test]
fn a_page_in_storage_form_is_taken_over() {
    let text = r#"<h1>Mooring</h1><p>Two&nbsp;people, <strong>always</strong>.</p>
<ac:structured-macro ac:name="info"><ac:parameter ac:name="title">Wind</ac:parameter><ac:rich-text-body><p>Stop at force 8.</p></ac:rich-text-body></ac:structured-macro>
<ac:structured-macro ac:name="code"><ac:parameter ac:name="language">sql</ac:parameter><ac:plain-text-body><![CDATA[SELECT 1 <
  2;]]></ac:plain-text-body></ac:structured-macro>
<ac:task-list><ac:task><ac:task-id>1</ac:task-id><ac:task-status>complete</ac:task-status><ac:task-body><span>Ropes</span></ac:task-body></ac:task>
<ac:task><ac:task-id>2</ac:task-id><ac:task-status>incomplete</ac:task-status><ac:task-body>Lights</ac:task-body></ac:task></ac:task-list>
<p>See <ac:link><ri:page ri:content-title="Berth plan" /><ac:plain-text-link-body><![CDATA[the plan]]></ac:plain-text-link-body></ac:link> and <ac:link><ri:page ri:content-title="Glossary" /></ac:link>
<ac:structured-macro ac:name="status"><ac:parameter ac:name="title">Open</ac:parameter><ac:parameter ac:name="colour">Green</ac:parameter></ac:structured-macro></p>
<ac:image><ri:attachment ri:filename="pier.png" /></ac:image>
<table><tbody><tr><th>Pier</th><th>Ship</th></tr><tr><td><p>1</p></td><td><ul><li>Heron</li></ul></td></tr></tbody></table>
<ac:structured-macro ac:name="expand"><ac:parameter ac:name="title">More</ac:parameter><ac:rich-text-body><p>Inside</p></ac:rich-text-body></ac:structured-macro>
<ac:structured-macro ac:name="gallery" />"#;
    let found = read(text);
    assert_eq!(found.left_out.iter().collect::<Vec<_>>(), ["gallery"]);
    let links: Vec<String> = found
        .blocks
        .iter()
        .flat_map(|block| {
            block
                .to_string()
                .split('"')
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|part| part.starts_with("import:"))
        .collect();
    assert_eq!(
        links,
        [
            "import:title:Berth plan",
            "import:title:Glossary",
            "import:file:pier.png"
        ]
    );
    let expected = "# Mooring\n\nTwo\u{a0}people, **always**.\n\n> [!NOTE]\n> **Wind**\n> \n> Stop at force 8.\n\n\
        ```sql\nSELECT 1 <\n  2;\n```\n\n- [x] Ropes\n- [ ] Lights\n\n\
        See the plan and Glossary `Open`\n\n*[pier.png]*\n\n\
        | Pier | Ship |\n| --- | --- |\n| 1 | Heron |\n\n**More**\n\nInside\n";
    assert_eq!(shown(found), expected);
}

#[test]
fn a_page_of_a_web_export_is_taken_over() {
    let text = r##"<!DOCTYPE html><html><head><title>HAR : Mooring</title><style>p > a {}</style></head><body><div id="breadcrumb-section"><ol><li>Home</li></ol></div>
<div id="main-content" class="wiki-content group"><h2 id="x">Before</h2><p>Read <a href="Berth-plan_12.html">the plan</a>, <a href="#x">up</a>,<br/>then <em>go</em>.</p>
<div class="toc-macro rbtoc1"><ul><li><a href="#x">Before</a></li></ul></div>
<ol><li>One<ul><li>Two</li></ul></li><li>Three</li></ol>
<div class="confluence-information-macro confluence-information-macro-warning"><p class="title">Wind</p><span class="aui-icon"></span><div class="confluence-information-macro-body"><p>Stop</p></div></div>
<div class="code panel pdl"><div class="codeContent panelContent pdl"><pre class="syntaxhighlighter-pre" data-syntaxhighlighter-params="brush: java; gutter: false">int a;
int b;</pre></div></div>
<ul class="inline-task-list"><li class="checked" data-inline-task-id="1">Done</li><li data-inline-task-id="2">Open</li></ul>
<p><span class="status-macro aui-lozenge aui-lozenge-success">GOOD</span> <time datetime="2026-01-02" class="date-past">02 Jan 2026</time></p>
<p><img class="confluence-embedded-image" src="attachments/12/34.png?width=100" data-linked-resource-default-alias="pier.png"></p>
<table class="confluenceTable"><tr><td colspan="2">a<table><tr><td>b</td><td>c</td></tr></table></td></tr></table></div>
<div class="pageSection group"><h2 id="attachments">Attachments:</h2><div class="greybox"><a href="attachments/12/34.png">pier.png</a></div></div></body></html>"##;
    let found = read(text);
    let all = document(found.blocks.clone()).to_string();
    for part in [
        "import:page:Berth-plan_12.html",
        "import:file:attachments/12/34.png?width=100",
        "\"2026-01-02\"",
        "\"toc\"",
        "\"colspan\":2",
    ] {
        assert!(all.contains(part), "{part} is missing in {all}");
    }
    let expected = "## Before\n\nRead the plan, up,  \nthen *go*.\n\n1. One\n    - Two\n1. Three\n\n\
        > [!WARNING]\n> **Wind**\n> \n> Stop\n\n```java\nint a;\nint b;\n```\n\n\
        - [x] Done\n- [ ] Open\n\n`GOOD` 2026-01-02\n\n*[pier.png]*\n\n| a<br>b<br>c |\n| --- |\n";
    assert_eq!(shown(found), expected);
}

#[test]
fn broken_markup_never_makes_a_broken_page() {
    for text in [
        "<table><tr><td><b>x",
        "</p></table><li>a",
        "<ac:link><ri:page",
        "<td>loose</td><tr>row</tr>",
        "<ul><ul><li><table><td><blockquote>q",
        "<details><summary>s<p>t</details>",
        "<ac:parameter ac:name=\"title\">x</ac:parameter>y",
        "<main>only this</main><p>not that",
        "&#0;&#xD800; <",
        "ä<é>",
    ] {
        let doc = document(read(text).blocks);
        assert_eq!(fault(&doc), None, "{text}");
        assert!(!doc.to_string().contains("not that"));
    }
}

#[test]
fn lists_that_fill_themselves_become_blocks() {
    let text = r#"<ac:structured-macro ac:name="children" /><ac:structured-macro ac:name="recently-updated" />
<ac:structured-macro ac:name="tasks-report-macro" /><ac:structured-macro ac:name="blog-posts" />
<ac:structured-macro ac:name="contentbylabel"><ac:parameter ac:name="cql">label = "crane rules" and space = currentSpace()</ac:parameter></ac:structured-macro>
<ac:structured-macro ac:name="contentbylabel"><ac:parameter ac:name="labels">pier,crew</ac:parameter></ac:structured-macro>
<ac:structured-macro ac:name="tasks-report-macro"><ac:parameter ac:name="labels">minutes</ac:parameter></ac:structured-macro>"#;
    let found = read(text);
    assert!(found.left_out.is_empty());
    let keys: Vec<&str> = found.blocks.iter().filter_map(key_of).collect();
    let wanted = [
        "children",
        "recent",
        "tasks",
        "posts",
        "label:crane:20:rules",
        "label:pier",
        "todo:minutes",
    ];
    assert_eq!(keys, wanted);
}
