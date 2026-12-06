package dev.ppcube.client;

/**
 * The service answered, and the answer is that the query cannot be answered as it is.
 *
 * <p>Not a transport failure: the same query gives the same refusal. The caller can correct the
 * query; {@link #code()} says what is wrong and {@link #at()} where.
 */
public final class MetricRefusedException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  /** Why the query is not answered. */
  public enum Code {
    /** A key, a day, an id or a value is not what it has to be. */
    INVALID_QUERY,
    /** The release has no such business metric. */
    UNKNOWN_METRIC,
    /** No metric of the release can be asked by that dimension. */
    UNKNOWN_DIMENSION,
    /** A time dimension as a grouping or in a filter; time is asked by {@code time}. */
    TIME_DIMENSION,
    /** The metric has no implementation of the id the query names. */
    UNKNOWN_IMPLEMENTATION,
    /** No implementation can answer; {@link #consideredJson()} says why of each. */
    NO_IMPLEMENTATION,
    /** A code this client does not know. */
    UNKNOWN
  }

  private final Code code;
  private final String at;
  private final String consideredJson;

  MetricRefusedException(Code code, String message, String at, String consideredJson) {
    super(message);
    this.code = code;
    this.at = at;
    this.consideredJson = consideredJson;
  }

  public Code code() {
    return code;
  }

  /** The place in the query, such as {@code filters[0].dimension}; {@code null} when it has none. */
  public String at() {
    return at;
  }

  /**
   * For {@link Code#NO_IMPLEMENTATION}: every implementation of the metric with the reasons it
   * does not fit, as JSON; otherwise {@code null}.
   */
  public String consideredJson() {
    return consideredJson;
  }
}
