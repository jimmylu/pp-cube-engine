package dev.ppcube.client;

import java.util.Objects;

/**
 * One question to the metric service: a release, and a query by business metric.
 *
 * <p>The query is JSON: {@code metric}, and optionally {@code dimensions}, {@code time},
 * {@code filters}, {@code needs}, {@code implementation}, {@code limit} and {@code timezone}. It
 * names a business metric and dimensions by their ids, never a view, a measure or a field.
 */
public final class MetricQuery {
  private final String businessLine;
  private final String version;
  private final String queryJson;
  private final String requestId;

  private MetricQuery(Builder builder) {
    this.businessLine = builder.businessLine;
    this.version = builder.version;
    this.queryJson = builder.queryJson;
    this.requestId = builder.requestId;
  }

  /**
   * A query on the release {@code version} of {@code businessLine}, such as
   * {@code property/claims} and {@code 2026-12}. Nothing says which version is in effect; the
   * caller names it.
   */
  public static Builder of(String businessLine, String version, String queryJson) {
    return new Builder(
        Objects.requireNonNull(businessLine, "businessLine"),
        Objects.requireNonNull(version, "version"),
        Objects.requireNonNull(queryJson, "queryJson"));
  }

  public String businessLine() {
    return businessLine;
  }

  public String version() {
    return version;
  }

  public String queryJson() {
    return queryJson;
  }

  public String requestId() {
    return requestId;
  }

  /** Builds a {@link MetricQuery}. */
  public static final class Builder {
    private final String businessLine;
    private final String version;
    private final String queryJson;
    private String requestId = "";

    private Builder(String businessLine, String version, String queryJson) {
      this.businessLine = businessLine;
      this.version = version;
      this.queryJson = queryJson;
    }

    /** For correlation in the service's log; a plain name, or it is not logged. */
    public Builder requestId(String requestId) {
      this.requestId = Objects.requireNonNull(requestId, "requestId");
      return this;
    }

    public MetricQuery build() {
      return new MetricQuery(this);
    }
  }
}
