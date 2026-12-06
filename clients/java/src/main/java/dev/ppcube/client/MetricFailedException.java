package dev.ppcube.client;

/**
 * The service answered, the query was fine, and a step failed.
 *
 * <p>The message names the step and carries no SQL, no value and nothing an engine wrote.
 */
public final class MetricFailedException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  /** Which step failed. */
  public enum Kind {
    /** The release is not there, not complete, or not what its record names. */
    RELEASE,
    /** The service has no connection for the implementation's data source. */
    NO_CONNECTION,
    /** The kernel did not compile the plan. */
    COMPILE,
    /** The engine gave no rows: unreachable, too slow, or it refused. May be worth a retry. */
    EXECUTE,
    /** The engine's rows are not the statement's answer. */
    ANSWER,
    /** A kind this client does not know. */
    UNKNOWN
  }

  private final Kind kind;

  MetricFailedException(Kind kind, String message) {
    super(message);
    this.kind = kind;
  }

  public Kind kind() {
    return kind;
  }
}
