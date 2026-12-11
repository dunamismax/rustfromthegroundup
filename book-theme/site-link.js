// Book edition only (mdBook, added through additional-js in book.toml).
// Puts a link at the top of every page to the same lesson on the course site,
// rustfromthegroundup.com (BUILD.md, D-6 and W5). Chapter file names are the
// site's lesson slugs, so /chapters/07-strings.html maps to
// /lessons/07-strings; the site's content tests keep the two in step.
(function () {
    'use strict';
    var site = 'https://rustfromthegroundup.com';
    var main = document.querySelector('main');
    if (!main) {
        return;
    }
    var path = window.location.pathname;
    var match = /\/chapters\/(\d{2}-[a-z0-9-]+)\.html$/.exec(path);
    // The setup and glossary pages have their own pages on the site too.
    var page = /\/(setup|glossary)\.html$/.exec(path);
    var link = document.createElement('a');
    if (match) {
        link.href = site + '/lessons/' + match[1];
        link.textContent = 'Read this lesson on rustfromthegroundup.com';
    } else if (page) {
        link.href = site + '/' + page[1];
        link.textContent = 'Read this page on rustfromthegroundup.com';
    } else {
        link.href = site + '/';
        link.textContent = 'Take the course at rustfromthegroundup.com';
    }
    var banner = document.createElement('aside');
    banner.className = 'site-link';
    banner.setAttribute('aria-label', 'Course website');
    var lead = document.createElement('strong');
    lead.textContent = 'Prefer the interactive edition? ';
    banner.appendChild(lead);
    banner.appendChild(link);
    banner.appendChild(
        document.createTextNode(': progress tracking, search, interactive quizzes, exercises, and Run in the Playground.')
    );
    main.insertBefore(banner, main.firstChild);
})();
