#include "backend.h"

#include <QClipboard>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QRegularExpression>
#include <QStandardPaths>
#include <QTextStream>
#include <QThread>

#include <cstdint>
#include <cstring>

#ifdef Q_OS_WIN
#include <windows.h>
#else
#include <dlfcn.h>
#endif

namespace {

using VersionFn = size_t (*)(uint8_t *, size_t);
using DetectProtoFn = size_t (*)(const char *, uint16_t, int, uint8_t *, size_t);
using Ipv6Fn = size_t (*)(const char *, uint8_t *, size_t);
using IsVipFn = bool (*)();

constexpr size_t BUF_SIZE = 8192;

struct ArticleMeta {
    const char *filename;
    const char *title;
    const char *icon;
    const char *summary;
    const char *image;
    bool vip;
};

const ArticleMeta ARTICLES[] = {
    {"home-network-optimization", "家庭宽带优化指南", "🏠", "从光猫、路由器到家庭组网的完整优化思路", "cat_cool_color.png", true},
    {"nat3-optimization-guide", "NAT3提升至NAT1教程", "⬆️", "端口受限锥到开放型的实操路径", "cat_happy_color.png", true},
    {"nat4-optimization-guide", "NAT4类型优化指南", "🐞", "对称型网络的可行优化方案", "cat_crying_color_maofan.png", true},
    {"what-is-nat", "什么是NAT类型？", "❓", "四种经典 NAT 与 RFC 5780 行为分类", "cat_thinking_color.png", false},
    {"nat-type-impact", "NAT类型对打洞的影响", "🔁", "映射与过滤如何决定 P2P 连通率", "cat_surprised_color.png", false},
    {"Set-the-ONT-to-bridge", "光猫改桥接指南", "🔌", "让路由器接管拨号，减少一层 NAT", "cat_love_color.png", false},
    {"console-nat-optimization-guide", "游戏主机 NAT 类型与优化指南", "🎮", "PS / Xbox / Switch 联机优化", "cat_playing_color_maofan.png", true},
    {"nat-game-latency-guide", "不同 NAT 类型的游戏延迟实测", "⚡", "NAT 类型与联机延迟的实测关系", "cat_eating_color_maofan.png", false},
    {"privacy-agreement", "隐私协议与用户服务协议", "📄", "本地数据处理说明", "cat_sleeping_color.png", false},
};

QString keyMap(const QString &key)
{
    if (key == "NAT 类型") return "natType";
    if (key == "映射行为") return "mapping";
    if (key == "过滤行为") return "filtering";
    if (key == "映射地址") return "mapped";
    if (key == "本地地址") return "local";
    if (key == "延迟") return "latency";
    if (key == "协议") return "protocol";
    if (key == "说明") return "message";
    return QString();
}

QString mappingCn(const QString &v)
{
    if (v == "Direct") return "公网直连";
    if (v == "EndpointIndependent") return "端点无关映射";
    if (v == "AddressDependent") return "地址相关映射";
    if (v == "AddressAndPortDependent") return "地址和端口相关映射";
    if (v == "UnsupportedServer") return "服务器不支持";
    if (v == "Failed") return "检测失败";
    if (v == "Unknown") return "映射行为未知";
    return v;
}

QString filteringCn(const QString &v)
{
    if (v == "EndpointIndependent") return "端点无关过滤";
    if (v == "AddressDependent") return "地址相关过滤";
    if (v == "AddressAndPortDependent") return "地址和端口相关过滤";
    if (v == "UnsupportedServer") return "服务器不支持";
    if (v == "Unknown") return "过滤行为未知";
    return v;
}

QString escapeHtml(const QString &s)
{
    QString r = s;
    r.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;");
    return r;
}

void *loadCoreLib(QString *pathOut, QString *errOut)
{
#ifdef Q_OS_WIN
    const char *names[] = {"netcat_core.dll"};
    for (const char *n : names) {
        HMODULE h = LoadLibraryA(n);
        if (h) {
            *pathOut = n;
            return reinterpret_cast<void *>(h);
        }
    }
    *errOut = "未找到 Rust core 动态库 (netcat_core.dll)";
    return nullptr;
#else
    const char *names[] = {
        "libnetcat_core.so",
        "libnetcat_core.so.1"
    };
    for (const char *n : names) {
        void *h = dlopen(n, RTLD_NOW | RTLD_LOCAL);
        if (h) {
            *pathOut = n;
            return h;
        }
    }
    *errOut = QString("Rust core 加载失败: %1").arg(dlerror() ? dlerror() : "unknown");
    return nullptr;
#endif
}

void *resolveSym(void *lib, const char *name)
{
    if (!lib) return nullptr;
#ifdef Q_OS_WIN
    return reinterpret_cast<void *>(GetProcAddress(reinterpret_cast<HMODULE>(lib), name));
#else
    return dlsym(lib, name);
#endif
}

} // namespace

NetCatBackend::NetCatBackend(QObject *parent)
    : QObject(parent),
      m_settings(nullptr),
      m_coreLib(nullptr),
      m_busy(false)
{
    const QString dataDir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    QDir().mkpath(dataDir);
    m_settings = new QSettings(dataDir + "/settings.ini", QSettings::IniFormat, this);
    m_articles = buildArticles();
    loadCore();
    loadHistory();
}

NetCatBackend::~NetCatBackend()
{
    if (m_coreLib) {
#ifdef Q_OS_WIN
        FreeLibrary(reinterpret_cast<HMODULE>(m_coreLib));
#else
        dlclose(m_coreLib);
#endif
        m_coreLib = nullptr;
    }
}

void NetCatBackend::loadCore()
{
    m_coreLib = loadCoreLib(&m_corePath, &m_coreError);
}

QString NetCatBackend::getSetting(const QString &key, const QVariant &def) const
{
    QVariant v = m_settings->value(key, def);
    return v.isNull() ? def.toString() : v.toString();
}

void NetCatBackend::setSetting(const QString &key, const QVariant &value)
{
    m_settings->setValue(key, value);
    m_settings->sync();
    emit settingsChanged();
}

QString NetCatBackend::theme() const { return getSetting("theme", "light"); }
void NetCatBackend::setTheme(const QString &value) { setSetting("theme", value); }
void NetCatBackend::setThemeSlot(const QString &value) { setTheme(value); }

QString NetCatBackend::stunServer() const { return getSetting("stunServer", "stun.miwifi.com:3478"); }
void NetCatBackend::setStunServer(const QString &value) { setSetting("stunServer", value); }
void NetCatBackend::setStunServerSlot(const QString &value) { setStunServer(value); }

int NetCatBackend::protocol() const { return m_settings->value("protocol", 0).toInt(); }
void NetCatBackend::setProtocol(int value) { setSetting("protocol", value); }
void NetCatBackend::setProtocolSlot(int value) { setProtocol(value); }

QStringList NetCatBackend::tags() const
{
    QStringList def = {"家里", "公司", "移动", "电信", "联通"};
    QVariant v = m_settings->value("tags", def);
    return v.toStringList().isEmpty() ? def : v.toStringList();
}

bool NetCatBackend::addTag(const QString &name)
{
    QString n = name.trimmed();
    QStringList list = tags();
    if (n.isEmpty() || list.contains(n) || list.size() >= 12) return false;
    list.append(n);
    setSetting("tags", list);
    return true;
}

void NetCatBackend::removeTag(const QString &name)
{
    QStringList list = tags();
    list.removeAll(name);
    setSetting("tags", list);
}

QString NetCatBackend::coreVersion() const
{
    auto fn = reinterpret_cast<VersionFn>(resolveSym(m_coreLib, "netcat_version"));
    if (!fn) return "unavailable";
    uint8_t buf[BUF_SIZE];
    size_t n = fn(buf, sizeof(buf));
    return QString::fromUtf8(reinterpret_cast<const char *>(buf), static_cast<int>(n));
}

bool NetCatBackend::isVip() const
{
    auto fn = reinterpret_cast<IsVipFn>(resolveSym(m_coreLib, "netcat_is_vip"));
    return fn ? fn() : true;
}

QString NetCatBackend::corePath() const { return m_corePath; }

QString NetCatBackend::classifyIPv6(const QString &address) const
{
    auto fn = reinterpret_cast<Ipv6Fn>(resolveSym(m_coreLib, "netcat_ipv6_classify_into"));
    if (!fn) return "Unknown||0";
    QByteArray a = address.toUtf8();
    uint8_t buf[BUF_SIZE];
    size_t n = fn(a.constData(), buf, sizeof(buf));
    return QString::fromUtf8(reinterpret_cast<const char *>(buf), static_cast<int>(n));
}

QPair<QString, QString> NetCatBackend::rfc5780Evaluation(const QString &mapping, const QString &filtering)
{
    if (mapping == "UnsupportedServer" || filtering == "UnsupportedServer")
        return {"不支持", "当前 STUN 服务器不支持完整的 RFC 5780 行为检测。"};
    if (mapping == "Failed")
        return {"检测失败", "映射行为测试未完成，请检查网络后重试。"};
    if (mapping == "Direct")
        return {"公网直连", "设备直接使用公网地址，未检测到地址转换。"};
    bool stable = (mapping == "Direct" || mapping == "EndpointIndependent");
    if (stable && filtering == "EndpointIndependent")
        return {"开放型组合", "映射和过滤限制较少，端到端连接能力较好。"};
    if (stable)
        return {"受限型组合", "映射较稳定，但入站流量会受到一定过滤限制。"};
    return {"严格型组合", "映射依赖目标地址或端口，端到端连接限制较多。"};
}

QVariantMap NetCatBackend::parseDetect(const QString &raw) const
{
    QVariantMap fields;
    const QStringList lines = raw.split('\n');
    for (const QString &line : lines) {
        int idx = line.indexOf(':');
        if (idx < 0) continue;
        QString k = keyMap(line.left(idx).trimmed());
        if (k.isEmpty()) continue;
        fields[k] = line.mid(idx + 1).trimmed();
    }

    QString mapped = fields.value("mapped", "null").toString();
    QString local = fields.value("local", "null").toString();
    QString mappedIp, mappedPort, localIp, localPort;
    auto splitAddr = [](const QString &a, QString &ip, QString &port) {
        int idx = a.lastIndexOf(':');
        if (idx >= 0) { ip = a.left(idx); port = a.mid(idx + 1); }
        else { ip = a; port = ""; }
        if (ip == "null") { ip.clear(); port.clear(); }
    };
    splitAddr(mapped, mappedIp, mappedPort);
    splitAddr(local, localIp, localPort);

    QString latency = fields.value("latency", "0").toString();
    latency.remove(QRegularExpression("\\D"));
    if (latency.isEmpty()) latency = "0";

    QString natFull = fields.value("natType", "Unknown").toString();
    QString natShort = natFull.split(" (").first();
    QString mappingRaw = fields.value("mapping", "Unknown").toString();
    QString filteringRaw = fields.value("filtering", "Unknown").toString();
    QString protocol = fields.value("protocol", "").toString();
    QString message = fields.value("message", "").toString();

    if (protocol.contains("5780")) {
        auto ev = rfc5780Evaluation(mappingRaw, filteringRaw);
        natShort = ev.first;
        natFull = ev.second;
        message = ev.second;
    }

    QVariantMap r;
    r["raw"] = raw;
    r["natType"] = natShort;
    r["natFull"] = natFull;
    r["mapping"] = mappingCn(mappingRaw);
    r["filtering"] = filteringCn(filteringRaw);
    r["mappingRaw"] = mappingRaw;
    r["filteringRaw"] = filteringRaw;
    r["mappedIP"] = mappedIp;
    r["mappedPort"] = mappedPort;
    r["localIP"] = localIp;
    r["localPort"] = localPort;
    r["latency"] = latency;
    r["protocol"] = protocol;
    r["message"] = message;
    return r;
}

void NetCatBackend::startDetection(const QString &host, int port, int proto)
{
    {
        QMutexLocker locker(&m_mutex);
        if (m_busy) {
            emit detectionFailed("已有检测任务正在运行");
            return;
        }
        m_busy = true;
    }
    QString h = host.isEmpty() ? "stun.miwifi.com" : host;
    int p = port ? port : 3478;
    QThread *t = QThread::create([this, h, p, proto]() { runDetect(h, p, proto); });
    t->setObjectName("netcat-detect");
    connect(t, &QThread::finished, t, &QObject::deleteLater);
    t->start();
}

void NetCatBackend::runDetect(const QString &host, int port, int proto)
{
    QString raw;
    QString err;
    do {
        auto fn = reinterpret_cast<DetectProtoFn>(resolveSym(m_coreLib, "netcat_detect_proto_into"));
        if (!fn) { err = m_coreError.isEmpty() ? "Rust core 不可用" : m_coreError; break; }
        QByteArray h = host.toUtf8();
        uint8_t buf[BUF_SIZE];
        size_t n = fn(h.constData(), static_cast<uint16_t>(port), proto, buf, sizeof(buf));
        raw = QString::fromUtf8(reinterpret_cast<const char *>(buf), static_cast<int>(n));
    } while (false);

    if (err.isEmpty()) {
        QVariantMap result = parseDetect(raw);
        appendHistory(result);
        emit detectionFinished(result);
    } else {
        emit detectionFailed(err);
    }
    QMutexLocker locker(&m_mutex);
    m_busy = false;
}

void NetCatBackend::loadHistory()
{
    const QString path = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + "/history.json";
    QFile f(path);
    if (!f.open(QIODevice::ReadOnly)) return;
    QJsonParseError pe;
    QJsonDocument doc = QJsonDocument::fromJson(f.readAll(), &pe);
    if (pe.error != QJsonParseError::NoError || !doc.isArray()) return;
    QVariantList list;
    for (const QJsonValue &v : doc.array()) {
        if (v.isObject()) list.append(v.toObject().toVariantMap());
    }
    m_history = list;
}

void NetCatBackend::saveHistory()
{
    const QString path = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + "/history.json";
    QJsonArray arr;
    for (const QVariant &v : m_history) {
        arr.append(QJsonObject::fromVariantMap(v.toMap()));
    }
    QFile f(path);
    if (f.open(QIODevice::WriteOnly | QIODevice::Truncate)) {
        f.write(QJsonDocument(arr).toJson(QJsonDocument::Indented));
    }
    emit historyChanged();
}

void NetCatBackend::appendHistory(const QVariantMap &result)
{
    QVariantMap rec = result;
    rec["timestamp"] = QDateTime::currentDateTime().toString("yyyy-MM-dd HH:mm:ss");
    m_history.insert(0, rec);
    while (m_history.size() > 100) m_history.removeLast();
    saveHistory();
}

QVariantList NetCatBackend::history() const { return m_history; }

void NetCatBackend::deleteHistory(int index)
{
    if (index >= 0 && index < m_history.size()) {
        m_history.removeAt(index);
        saveHistory();
    }
}

void NetCatBackend::clearHistory()
{
    m_history.clear();
    saveHistory();
}

QVariantList NetCatBackend::buildArticles() const
{
    QVariantList out;
    for (const ArticleMeta &m : ARTICLES) {
        QString path = QString(":/assets/articles/%1.md").arg(m.filename);
        if (!QFile::exists(path)) continue;
        QVariantMap item;
        item["filename"] = m.filename;
        item["title"] = QString::fromUtf8(m.title);
        item["icon"] = QString::fromUtf8(m.icon);
        item["summary"] = QString::fromUtf8(m.summary);
        item["image"] = m.image;
        item["vip"] = m.vip;
        out.append(item);
    }
    return out;
}

QVariantList NetCatBackend::articles() const { return m_articles; }

QString NetCatBackend::markdownToHtml(const QString &text)
{
    QStringList lines = text.split('\n');
    if (!lines.isEmpty() && lines.first().trimmed().startsWith("# "))
        lines.removeFirst();

    QStringList out;
    bool inList = false;
    QRegularExpression headingRe("^(#{1,6})\\s+(.*)$");
    QRegularExpression boldRe("\\*\\*(.+?)\\*\\*");
    QRegularExpression codeRe("`(.+?)`");
    for (QString raw : lines) {
        QString line = raw.trimmed();
        if (line.isEmpty()) {
            if (inList) { out.append("</ul>"); inList = false; }
            continue;
        }
        QString esc = escapeHtml(line);
        esc.replace(boldRe, "<b>\\1</b>");
        esc.replace(codeRe, "<code>\\1</code>");
        QRegularExpressionMatch hm = headingRe.match(line);
        if (hm.hasMatch()) {
            int level = hm.captured(1).size();
            out.append(QString("<h%1>%2</h%1>").arg(level).arg(escapeHtml(hm.captured(2))));
        } else if (line.startsWith("- ") || line.startsWith("* ")) {
            if (!inList) { out.append("<ul>"); inList = true; }
            out.append("<li>" + esc.mid(2) + "</li>");
        } else if (QRegularExpression("^\\d+\\.\\s").match(line).hasMatch()) {
            if (!inList) { out.append("<ul>"); inList = true; }
            out.append("<li>" + esc + "</li>");
        } else if (line.startsWith("![")) {
            continue;
        } else {
            if (inList) { out.append("</ul>"); inList = false; }
            out.append("<p>" + esc + "</p>");
        }
    }
    if (inList) out.append("</ul>");
    return QStringLiteral("<style>body{color:#1C1C1E;font-family:'Microsoft YaHei',sans-serif;}"
                          "h1{font-size:26px;margin:8px 0 18px;}h2{font-size:20px;margin:22px 0 10px;color:#007AFF;}"
                          "h3{font-size:17px;margin:18px 0 8px;}p,li{font-size:14px;line-height:1.8;}"
                          "code{background:#E8E8ED;padding:1px 5px;border-radius:4px;}</style>")
           + out.join("");
}

QString NetCatBackend::articleHtml(const QString &filename) const
{
    QString name = QFileInfo(filename).fileName();
    if (!name.endsWith(".md")) name += ".md";
    QFile f(":/assets/articles/" + name);
    if (!f.open(QIODevice::ReadOnly | QIODevice::Text)) return "<h3>文章不存在</h3>";
    return markdownToHtml(QString::fromUtf8(f.readAll()));
}

QUrl NetCatBackend::assetUrl(const QString &name) const
{
    return QUrl("qrc:/assets/images/" + QFileInfo(name).fileName());
}

void NetCatBackend::copyToClipboard(const QString &text) const
{
    if (QGuiApplication::clipboard()) QGuiApplication::clipboard()->setText(text);
}

QString NetCatBackend::shareText(const QVariantMap &r) const
{
    return QString("NET CAT 检测结果\n"
                   "NAT 类型：%1\n"
                   "公网地址：%2:%3\n"
                   "映射行为：%4\n"
                   "过滤行为：%5\n"
                   "延迟：%6 ms\n"
                   "协议：%7")
        .arg(r.value("natType", "Unknown").toString(),
             r.value("mappedIP", "-").toString(),
             r.value("mappedPort", "-").toString(),
             r.value("mapping", "-").toString(),
             r.value("filtering", "-").toString(),
             r.value("latency", "0").toString(),
             r.value("protocol", "-").toString());
}
