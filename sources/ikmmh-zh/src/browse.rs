use super::{
    args, bytes, execute, feature, fetch, host, ident, image_url, member, number, payload_buf, q,
    required, sa, st, text, trim_ascii, uq, wn, write_error, write_url_encoded, All, Owned, R, WEB,
};
use koma_source_sdk::{localization::Catalog, runtime::Context};

const METADATA: &[u8] = include_bytes!("../metadata.json");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Catalog,
    Weekly,
    Rank(&'static [u8]),
    Search,
}

const LISTINGS: &[(Section, &[u8], &str, &str)] = &[
    (
        Section::Catalog,
        b"listing:category",
        "listing.catalog",
        "全部漫画",
    ),
    (
        Section::Weekly,
        b"listing:weekly",
        "listing.weekly",
        "本周更新",
    ),
    (
        Section::Rank(b"rdj"),
        b"listing:rank:day",
        "listing.day",
        "日点击榜",
    ),
    (
        Section::Rank(b"zdj"),
        b"listing:rank:week",
        "listing.week",
        "周点击榜",
    ),
    (
        Section::Rank(b"ydj"),
        b"listing:rank:month",
        "listing.month",
        "月点击榜",
    ),
    (
        Section::Rank(b"alldj"),
        b"listing:rank:all",
        "listing.all",
        "总点击榜",
    ),
    (
        Section::Rank(b"allfav"),
        b"listing:rank:favorites",
        "listing.favorites",
        "总收藏榜",
    ),
];

// The catalog takes one choice per dimension. Keep site values, including 後宫,
// verbatim for routing. The visible labels may be localized independently.
type Choice = (&'static str, &'static str, &'static str);
const AREAS: &[Choice] = &[
    ("9", "filter.all", "全部"),
    ("1", "area.jp", "日漫"),
    ("2", "area.hk_tw", "港台"),
    ("3", "area.us", "美漫"),
    ("4", "area.cn", "国漫"),
    ("5", "area.kr", "韩漫"),
    ("6", "area.other", "未分类"),
];
const STATUSES: &[Choice] = &[
    ("3", "filter.all", "全部"),
    ("4", "status.ongoing", "连载中"),
    ("1", "status.completed", "已完结"),
];
const GENRES: &[&str] = &[
    "全部",
    "长条",
    "大女主",
    "百合",
    "耽美",
    "纯爱",
    "後宫",
    "韩漫",
    "奇幻",
    "轻小说",
    "生活",
    "悬疑",
    "格斗",
    "搞笑",
    "伪娘",
    "竞技",
    "职场",
    "萌系",
    "冒险",
    "治愈",
    "都市",
    "霸总",
    "神鬼",
    "侦探",
    "爱情",
    "古风",
    "欢乐向",
    "科幻",
    "穿越",
    "性转换",
    "校园",
    "美食",
    "剧情",
    "热血",
    "节操",
    "励志",
    "异世界",
    "历史",
    "战争",
    "恐怖",
];

fn localized(
    out: &mut [u8],
    n: &mut usize,
    catalog: &Catalog<'_>,
    ctx: &Context<'_>,
    key: &str,
    fallback: &str,
) -> R<()> {
    let mut buf = [0; 128];
    let label = catalog
        .text(ctx, key, fallback, &mut buf)
        .unwrap_or(fallback);
    q(out, n, label.as_bytes())
}

fn listings(r: &[u8]) -> R<usize> {
    let catalog = Catalog::from_metadata(METADATA).map_err(|_| "listing labels")?;
    let ctx = Context::from_request(r);
    let out = payload_buf();
    let mut n = 0;
    bytes(out, &mut n, b"{\"listings\":[")?;
    for (i, (section, id, key, label)) in LISTINGS.iter().enumerate() {
        if i > 0 {
            bytes(out, &mut n, b",")?;
        }
        bytes(out, &mut n, b"{\"id\":")?;
        q(out, &mut n, id)?;
        bytes(out, &mut n, b",\"name\":")?;
        localized(out, &mut n, &catalog, &ctx, key, label)?;
        bytes(
            out,
            &mut n,
            match section {
                Section::Catalog => {
                    b",\"kind\":\"popular\",\"supportsPaging\":true,\"supportsFilters\":true}"
                }
                Section::Weekly => {
                    b",\"kind\":\"latest\",\"supportsPaging\":true,\"supportsFilters\":false}"
                }
                _ => b",\"supportsPaging\":false,\"supportsFilters\":false}",
            },
        )?;
    }
    bytes(out, &mut n, b"]}")?;
    Ok(n)
}

fn filters(r: &[u8]) -> R<usize> {
    let catalog = Catalog::from_metadata(METADATA).map_err(|_| "filter labels")?;
    let ctx = Context::from_request(r);
    let out = payload_buf();
    let mut n = 0;
    bytes(out, &mut n, b"{\"filters\":[")?;
    let fields = [
        ("area", "filter.area", "地区", AREAS),
        ("genre", "filter.genre", "题材", &[]),
        ("status", "filter.status", "连载状态", STATUSES),
    ];
    for (i, (id, key, label, choices)) in fields.into_iter().enumerate() {
        if i > 0 {
            bytes(out, &mut n, b",")?;
        }
        bytes(
            out,
            &mut n,
            b"{\"type\":\"select\",\"scope\":\"browse\",\"id\":",
        )?;
        q(out, &mut n, id.as_bytes())?;
        bytes(out, &mut n, b",\"name\":")?;
        localized(out, &mut n, &catalog, &ctx, key, label)?;
        bytes(out, &mut n, b",\"options\":[")?;
        let genre_options = GENRES.iter().map(|genre| match *genre {
            "全部" => (*genre, "filter.all", *genre),
            "後宫" => (*genre, "genre.harem", "后宫"),
            _ => (*genre, "", *genre),
        });
        for (j, (value, key, label)) in choices
            .iter()
            .copied()
            .chain(genre_options.filter(|_| id == "genre"))
            .enumerate()
        {
            if j > 0 {
                bytes(out, &mut n, b",")?;
            }
            bytes(out, &mut n, b"{\"id\":")?;
            q(out, &mut n, value.as_bytes())?;
            bytes(out, &mut n, b",\"name\":")?;
            localized(out, &mut n, &catalog, &ctx, key, label)?;
            bytes(out, &mut n, b"}")?;
        }
        bytes(out, &mut n, b"]}")?;
    }
    bytes(out, &mut n, b"]}")?;
    Ok(n)
}

pub(super) fn run_get_listings(r: &[u8]) -> u32 {
    execute("get_listings", listings(r))
}

pub(super) fn run_get_filters(r: &[u8]) -> u32 {
    if !feature(r, b"source_filter_scope_header_v1") {
        return write_error("get_filters", "not_supported", "not supported");
    }
    execute("get_filters", filters(r))
}

fn cursor(a: &[u8], section: Section) -> R<usize> {
    let Some(p) = member(a, b"page")?.filter(|v| *v != b"null") else {
        return Ok(1);
    };
    let Some(c) = member(p, b"cursor")?.filter(|v| *v != b"null") else {
        return Ok(1);
    };
    let mut b = [0; 64];
    let c = uq(c, &mut b)?;
    if c.is_empty() {
        return Ok(1);
    }
    let (prefix, last) = cursor_range(section)?;
    let page = c
        .strip_prefix(prefix)
        .and_then(number)
        .ok_or("listing cursor")?;
    if !(2..=last).contains(&page) {
        return Err("listing page");
    }
    Ok(page)
}

fn cursor_range(section: Section) -> R<(&'static [u8], usize)> {
    match section {
        Section::Catalog => Ok((b"ikcat:", 1024)),
        // /update/{1..7} represents Monday through Sunday, not ordinary pages.
        Section::Weekly => Ok((b"ikweek:", 7)),
        _ => Err("finite listing cursor"),
    }
}

fn selected<'a>(filters: &[u8], key: &[u8], out: &'a mut [u8]) -> R<&'a str> {
    let Some(value) = member(filters, key)? else {
        return Ok("");
    };
    core::str::from_utf8(uq(value, out)?).map_err(|_| "filter text")
}

fn catalog_url(url: &mut [u8], n: &mut usize, a: &[u8], page: usize) -> R<()> {
    let filters = member(a, b"filters")?
        .filter(|v| *v != b"null")
        .unwrap_or(b"{}");
    let mut area_buffer = [0; 32];
    let mut genre_buffer = [0; 128];
    let mut status_buffer = [0; 32];
    let area = selected(filters, b"area", &mut area_buffer)?;
    let genre = selected(filters, b"genre", &mut genre_buffer)?;
    let status = selected(filters, b"status", &mut status_buffer)?;
    let area = AREAS
        .iter()
        .find(|choice| choice.0 == area)
        .unwrap_or(&AREAS[0])
        .0;
    let status = STATUSES
        .iter()
        .find(|choice| choice.0 == status)
        .unwrap_or(&STATUSES[0])
        .0;
    let genre = if GENRES.contains(&genre) {
        genre
    } else {
        GENRES[0]
    };
    bytes(url, n, b"/booklists/")?;
    bytes(url, n, area.as_bytes())?;
    bytes(url, n, b"/")?;
    if !write_url_encoded(url, n, genre.as_bytes()) {
        return Err("genre capacity");
    }
    bytes(url, n, b"/")?;
    bytes(url, n, status.as_bytes())?;
    bytes(url, n, b"/")?;
    wn(url, n, page)?;
    bytes(url, n, b".html")
}

fn listing_cards(doc: &Owned, section: Section) -> R<(Owned, All, bool)> {
    if matches!(section, Section::Rank(_)) {
        if let Ok(root) = host::html_select(doc.0, b"ul.comic-sort-list.acgn-comic-list") {
            let container = Owned(root);
            let cards = All::new(container.0, b"li.comic-item")?;
            if cards.len > 0 {
                return Ok((container, cards, true));
            }
        }
    }
    let (root_selector, card_selector): (&[u8], &[u8]) = match section {
        Section::Weekly => (b".update-body", b"li.item.comic-item"),
        Section::Rank(_) => (b".rank-comic-list", b"h3.comic-name > a[href]"),
        _ => (b"#js_comicSortList", b"li.item.comic-item"),
    };
    let container =
        Owned(host::html_select(doc.0, root_selector).map_err(|_| "listing container")?);
    let cards = All::new(container.0, card_selector)?;
    Ok((container, cards, false))
}

fn rank_cover_is_valid(url: &[u8]) -> bool {
    image_url(url).is_ok()
        || url.len() < 1024
            && url
                .strip_prefix(b"https://pppic.greenkosovo.com/manwa/cover/")
                .is_some_and(|path| super::valid_image_path(path, false))
}

pub(super) fn list(r: &[u8], search: bool) -> R<usize> {
    let a = args(r)?;
    let section = if search {
        Section::Search
    } else {
        let id = text(a, b"listingId")?;
        LISTINGS
            .iter()
            .find(|(_, key, _, _)| *key == id)
            .map(|(section, _, _, _)| *section)
            .ok_or("listing identity")?
    };
    let page = cursor(a, section)?;
    let mut u = [0; 8192];
    let mut n = 0;
    bytes(&mut u, &mut n, WEB)?;
    match section {
        Section::Catalog => catalog_url(&mut u, &mut n, a, page)?,
        Section::Search => {
            let mut qb = [0; 2048];
            let query = uq(required(a, b"query")?, &mut qb)?;
            if trim_ascii(query).is_empty() {
                return Err("empty query");
            }
            bytes(&mut u, &mut n, b"/search?searchkey=")?;
            if !write_url_encoded(&mut u, &mut n, query) {
                return Err("query capacity");
            }
        }
        Section::Weekly => {
            bytes(&mut u, &mut n, b"/update/")?;
            wn(&mut u, &mut n, page)?;
            bytes(&mut u, &mut n, b".html")?;
        }
        Section::Rank(rank) => {
            bytes(&mut u, &mut n, b"/top/")?;
            bytes(&mut u, &mut n, rank)?;
            bytes(&mut u, &mut n, b".html")?;
        }
    }

    let ranked = matches!(section, Section::Rank(_));
    let url = &u[..n];
    let doc = if ranked {
        match super::fetch_rank_document(url) {
            Err("rank template unavailable") => fetch(url)?,
            other => other?,
        }
    } else {
        fetch(url)?
    };
    let (container, cards, desktop_rank) = listing_cards(&doc, section)?;
    if section == Section::Catalog && cards.len > 48 {
        return Err("category count");
    }

    let out = payload_buf();
    let mut z = 0;
    bytes(out, &mut z, b"{\"items\":[")?;
    let mut seen = [0usize; 1000];
    for i in 0..cards.len {
        let d = cards.at(i);
        let mut hb = [0; 128];
        let href = if desktop_rank {
            sa(d, b"h3.comic-name > a[href]", b"href", &mut hb)?
        } else if ranked {
            super::attr(d, b"href", &mut hb)?
        } else {
            sa(d, b"a[href]", b"href", &mut hb)?
        };
        let id = ident(
            href.strip_prefix(b"/book/")
                .and_then(|x| x.strip_suffix(b"/"))
                .ok_or("card href")?,
        )?;
        let ni = number(id).ok_or("card identity")?;
        if seen[..i].contains(&ni) {
            return Err("card duplicate");
        }
        seen[i] = ni;
        let mut tb = [0; 8192];
        let mut rank_label = [0; 32];
        let title = if desktop_rank {
            let title = st(d, b"h3.comic-name > a", &mut tb)?;
            if let Ok(label) = st(d, b"h3.comic-name > a > span", &mut rank_label) {
                trim_ascii(title.strip_prefix(label).unwrap_or(title))
            } else {
                title
            }
        } else if ranked {
            super::txt(d, &mut tb)?
        } else {
            st(d, b"p.title", &mut tb)?
        };
        if title.is_empty() {
            return Err("card title");
        }
        let mut cb = [0; 1024];
        let cover = if desktop_rank {
            // The cover link and title are in this same ranked work row.
            let mut selector = [0; 180];
            let selector = super::make(
                &[b"a.acgn-thumbnail[href=\"", href, b"\"] img.cover"],
                &mut selector,
            )?;
            sa(d, selector, b"src", &mut cb).ok()
        } else if ranked {
            // Only the three leading entries in the mobile ranking include covers.
            if i < 3 {
                let mut selector = [0; 180];
                let selector = super::make(
                    &[b"a.comic-cover-link[href=\"", href, b"\"] img.comic-cover"],
                    &mut selector,
                )?;
                sa(container.0, selector, b"src", &mut cb).ok()
            } else {
                None
            }
        } else {
            sa(d, b"img.img", b"src", &mut cb).ok()
        }
        .filter(|url| {
            if ranked {
                rank_cover_is_valid(url)
            } else {
                image_url(url).is_ok()
            }
        });
        if i > 0 {
            bytes(out, &mut z, b",")?;
        }
        bytes(out, &mut z, b"{\"id\":")?;
        let mut ib = [0; 64];
        q(out, &mut z, super::make(&[b"ik:zh:", id], &mut ib)?)?;
        bytes(out, &mut z, b",\"title\":")?;
        q(out, &mut z, title)?;
        if let Some(cover) = cover {
            bytes(out, &mut z, b",\"coverUrl\":")?;
            q(out, &mut z, cover)?;
            if ranked {
                // The original ranking publishes this URL. Passing it to the
                // host directly skips the detail-backed legacy cover resolver.
                bytes(out, &mut z, b",\"cover\":{\"kind\":\"url\",\"url\":")?;
                q(out, &mut z, cover)?;
                bytes(out, &mut z, b",\"headers\":{}}")?;
            }
        }
        bytes(out, &mut z, b",\"contentRating\":\"unknown\"}")?;
    }
    let more = match section {
        Section::Catalog => cards.len == 48 && page < 1024,
        Section::Weekly => page < 7,
        _ => false,
    };
    bytes(
        out,
        &mut z,
        if more {
            b"],\"page\":{\"hasMore\":true,\"nextCursor\":"
        } else {
            b"],\"page\":{\"hasMore\":false,\"nextCursor\":"
        },
    )?;
    if more {
        let (prefix, _) = cursor_range(section)?;
        let mut c = [0; 64];
        let mut cn = 0;
        bytes(&mut c, &mut cn, prefix)?;
        wn(&mut c, &mut cn, page + 1)?;
        q(out, &mut z, &c[..cn])?;
    } else {
        bytes(out, &mut z, b"null")?;
    }
    bytes(out, &mut z, b"}}")?;
    Ok(z)
}
