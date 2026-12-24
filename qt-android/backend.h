#ifndef NETCAT_BACKEND_H
#define NETCAT_BACKEND_H

#include <QObject>
#include <QSettings>
#include <QStringList>
#include <QUrl>
#include <QVariantList>
#include <QVariantMap>
#include <QMutex>

class NetCatBackend : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString theme READ theme WRITE setTheme NOTIFY settingsChanged)
    Q_PROPERTY(QString stunServer READ stunServer WRITE setStunServer NOTIFY settingsChanged)
    Q_PROPERTY(int protocol READ protocol WRITE setProtocol NOTIFY settingsChanged)
    Q_PROPERTY(QStringList tags READ tags NOTIFY settingsChanged)
    Q_PROPERTY(QVariantList history READ history NOTIFY historyChanged)
    Q_PROPERTY(QVariantList articles READ articles CONSTANT)

public:
    explicit NetCatBackend(QObject *parent = nullptr);
    ~NetCatBackend() override;

    QString theme() const;
    void setTheme(const QString &value);
    QString stunServer() const;
    void setStunServer(const QString &value);
    int protocol() const;
    void setProtocol(int value);
    QStringList tags() const;
    QVariantList history() const;
    QVariantList articles() const;

public slots:
    void startDetection(const QString &host, int port, int protocol);
    QString classifyIPv6(const QString &address) const;
    QString coreVersion() const;
    bool isVip() const;
    QString corePath() const;
    void setThemeSlot(const QString &value);
    void setStunServerSlot(const QString &value);
    void setProtocolSlot(int value);
    bool addTag(const QString &name);
    void removeTag(const QString &name);
    void deleteHistory(int index);
    void clearHistory();
    QString articleHtml(const QString &filename) const;
    QUrl assetUrl(const QString &name) const;
    void copyToClipboard(const QString &text) const;
    QString shareText(const QVariantMap &result) const;

signals:
    void detectionFinished(const QVariantMap &result);
    void detectionFailed(const QString &message);
    void historyChanged();
    void settingsChanged();

private:
    void loadCore();
    QVariantMap parseDetect(const QString &raw) const;
    void runDetect(const QString &host, int port, int proto);
    QString getSetting(const QString &key, const QVariant &def) const;
    void setSetting(const QString &key, const QVariant &value);
    void loadHistory();
    void saveHistory();
    void appendHistory(const QVariantMap &result);
    QVariantList buildArticles() const;
    static QString markdownToHtml(const QString &text);
    static QPair<QString, QString> rfc5780Evaluation(const QString &mapping, const QString &filtering);

    QSettings *m_settings;
    QVariantList m_history;
    QVariantList m_articles;
    void *m_coreLib;
    QString m_corePath;
    QString m_coreError;
    bool m_busy;
    mutable QMutex m_mutex;
};

#endif // NETCAT_BACKEND_H
