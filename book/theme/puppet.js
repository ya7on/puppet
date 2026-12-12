// mdBook loads additional scripts after applying its bundled highlighter.
hljs.registerLanguage("puppet", () => ({
    contains: [
        hljs.C_LINE_COMMENT_MODE,
        { className: "keyword", begin: /\b[A-Z]\w*(?=(?:\s+[A-Za-z_]\w*)?\s*\{)/ },
        { className: "attr", begin: /\b[A-Za-z_]\w*(?=\s*:)/ },
        { className: "number", begin: /#[0-9a-fA-F]{6}|-?\b\d+(?:\.\d+)?/ },
    ],
}));

document.querySelectorAll("pre code.language-puppet").forEach(block => hljs.highlightBlock(block));
