package dev.ppcube.client;

import dev.ppcube.metric.v1.CheckResponse;
import dev.ppcube.metric.v1.ComputeResponse;
import dev.ppcube.metric.v1.Failure;
import dev.ppcube.metric.v1.GetMetricRequest;
import dev.ppcube.metric.v1.GetMetricResponse;
import dev.ppcube.metric.v1.ListMetricsRequest;
import dev.ppcube.metric.v1.ListMetricsResponse;
import dev.ppcube.metric.v1.MetricServiceGrpc;
import dev.ppcube.metric.v1.QueryRequest;
import dev.ppcube.metric.v1.Refusal;
import dev.ppcube.metric.v1.Release;
import io.grpc.CallOptions;
import io.grpc.Channel;
import io.grpc.ClientCall;
import io.grpc.ClientInterceptor;
import io.grpc.ForwardingClientCall.SimpleForwardingClientCall;
import io.grpc.Grpc;
import io.grpc.InsecureChannelCredentials;
import io.grpc.ManagedChannel;
import io.grpc.Metadata;
import io.grpc.MethodDescriptor;
import io.grpc.TlsChannelCredentials;
import java.io.IOException;
import java.nio.file.Path;
import java.time.Duration;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.TimeUnit;

/**
 * A client of the pp-cube-engine metric service: a query by business metric in, rows and what they
 * rest on out. The service plans, compiles and executes; this client executes nothing.
 *
 * <p>It is thread-safe and holds one connection; make one and share it. There are three ways a
 * call does not return an answer:
 *
 * <ul>
 *   <li>{@link MetricRefusedException}: the query cannot be answered as it is. Correct it.
 *   <li>{@link MetricFailedException}: the query is fine and a step failed.
 *   <li>{@link io.grpc.StatusRuntimeException}: the call itself failed: UNAUTHENTICATED for a
 *       missing or wrong token, RESOURCE_EXHAUSTED when the service is computing as much as it
 *       may (back off), INVALID_ARGUMENT for a request without a release, DEADLINE_EXCEEDED,
 *       UNAVAILABLE.
 * </ul>
 */
public final class MetricClient implements AutoCloseable {
  private static final Metadata.Key<String> AUTHORIZATION =
      Metadata.Key.of("authorization", Metadata.ASCII_STRING_MARSHALLER);

  private final ManagedChannel owned;
  private final MetricServiceGrpc.MetricServiceBlockingStub stub;
  private final Duration deadline;

  private MetricClient(ManagedChannel owned, Channel channel, String token, Duration deadline) {
    this.owned = owned;
    MetricServiceGrpc.MetricServiceBlockingStub plain = MetricServiceGrpc.newBlockingStub(channel);
    this.stub = token == null ? plain : plain.withInterceptors(new Bearer(token));
    this.deadline = deadline;
  }

  /** A client of the service at {@code target}, such as {@code metrics.internal:50061}. */
  public static Builder to(String target) {
    return new Builder(Objects.requireNonNull(target, "target"));
  }

  /**
   * Computes a query on an engine and returns its rows with their basis.
   *
   * @throws MetricRefusedException when the query cannot be answered as it is
   * @throws MetricFailedException when a step failed
   * @throws io.grpc.StatusRuntimeException when the call itself failed
   */
  public MetricAnswer compute(MetricQuery query) {
    ComputeResponse response = timed().compute(request(query));
    switch (response.getResultCase()) {
      case ANSWER:
        return new MetricAnswer(response.getAnswer());
      case REFUSAL:
        throw refused(response.getRefusal());
      case FAILURE:
        throw failed(response.getFailure());
      default:
        throw new IllegalStateException("The service returned no answer, refusal or failure");
    }
  }

  /**
   * How a query would be answered, without executing it: the plan as JSON, with the
   * implementation that answers, every implementation considered, the Cube query and the columns.
   *
   * @throws MetricRefusedException when the query cannot be answered as it is
   * @throws MetricFailedException when the release cannot be opened
   */
  public String check(MetricQuery query) {
    CheckResponse response = timed().check(request(query));
    switch (response.getResultCase()) {
      case PLAN_JSON:
        return response.getPlanJson();
      case REFUSAL:
        throw refused(response.getRefusal());
      case FAILURE:
        throw failed(response.getFailure());
      default:
        throw new IllegalStateException("The service returned no plan, refusal or failure");
    }
  }

  /**
   * The business metrics of a release, by id.
   *
   * @throws MetricFailedException when the release cannot be opened
   */
  public List<MetricSummary> metrics(String businessLine, String version) {
    ListMetricsResponse response =
        timed()
            .listMetrics(
                ListMetricsRequest.newBuilder().setRelease(release(businessLine, version)).build());
    switch (response.getResultCase()) {
      case METRICS:
        List<MetricSummary> metrics = new ArrayList<>(response.getMetrics().getMetricsCount());
        for (dev.ppcube.metric.v1.MetricSummary summary : response.getMetrics().getMetricsList()) {
          metrics.add(new MetricSummary(summary));
        }
        return Collections.unmodifiableList(metrics);
      case FAILURE:
        throw failed(response.getFailure());
      default:
        throw new IllegalStateException("The service returned neither metrics nor a failure");
    }
  }

  /**
   * One business metric as JSON: its name, unit and precision, and each implementation side by
   * side with its profile, coverage, dimensions, what it computes and in what it differs from the
   * primary one.
   *
   * @throws MetricRefusedException UNKNOWN_METRIC when the release has no such metric
   * @throws MetricFailedException when the release cannot be opened
   */
  public String metric(String businessLine, String version, String metric) {
    GetMetricResponse response =
        timed()
            .getMetric(
                GetMetricRequest.newBuilder()
                    .setRelease(release(businessLine, version))
                    .setMetric(Objects.requireNonNull(metric, "metric"))
                    .build());
    switch (response.getResultCase()) {
      case METRIC_JSON:
        return response.getMetricJson();
      case REFUSAL:
        throw refused(response.getRefusal());
      case FAILURE:
        throw failed(response.getFailure());
      default:
        throw new IllegalStateException("The service returned no metric, refusal or failure");
    }
  }

  private static Release release(String businessLine, String version) {
    return Release.newBuilder()
        .setBusinessLine(Objects.requireNonNull(businessLine, "businessLine"))
        .setVersion(Objects.requireNonNull(version, "version"))
        .build();
  }

  private static QueryRequest request(MetricQuery query) {
    return QueryRequest.newBuilder()
        .setRelease(release(query.businessLine(), query.version()))
        .setQueryJson(query.queryJson())
        .setRequestId(query.requestId())
        .build();
  }

  private MetricServiceGrpc.MetricServiceBlockingStub timed() {
    return stub.withDeadlineAfter(deadline.toMillis(), TimeUnit.MILLISECONDS);
  }

  private static MetricRefusedException refused(Refusal refusal) {
    MetricRefusedException.Code code;
    switch (refusal.getCode()) {
      case REFUSAL_CODE_INVALID_QUERY:
        code = MetricRefusedException.Code.INVALID_QUERY;
        break;
      case REFUSAL_CODE_UNKNOWN_METRIC:
        code = MetricRefusedException.Code.UNKNOWN_METRIC;
        break;
      case REFUSAL_CODE_UNKNOWN_DIMENSION:
        code = MetricRefusedException.Code.UNKNOWN_DIMENSION;
        break;
      case REFUSAL_CODE_TIME_DIMENSION:
        code = MetricRefusedException.Code.TIME_DIMENSION;
        break;
      case REFUSAL_CODE_UNKNOWN_IMPLEMENTATION:
        code = MetricRefusedException.Code.UNKNOWN_IMPLEMENTATION;
        break;
      case REFUSAL_CODE_NO_IMPLEMENTATION:
        code = MetricRefusedException.Code.NO_IMPLEMENTATION;
        break;
      default:
        // A code a newer service added. Still a refusal: the caller is to correct the query.
        code = MetricRefusedException.Code.UNKNOWN;
        break;
    }
    return new MetricRefusedException(
        code,
        refusal.getMessage(),
        refusal.hasAt() ? refusal.getAt() : null,
        refusal.hasConsideredJson() ? refusal.getConsideredJson() : null);
  }

  private static MetricFailedException failed(Failure failure) {
    MetricFailedException.Kind kind;
    switch (failure.getKind()) {
      case FAILURE_KIND_RELEASE:
        kind = MetricFailedException.Kind.RELEASE;
        break;
      case FAILURE_KIND_NO_CONNECTION:
        kind = MetricFailedException.Kind.NO_CONNECTION;
        break;
      case FAILURE_KIND_COMPILE:
        kind = MetricFailedException.Kind.COMPILE;
        break;
      case FAILURE_KIND_EXECUTE:
        kind = MetricFailedException.Kind.EXECUTE;
        break;
      case FAILURE_KIND_ANSWER:
        kind = MetricFailedException.Kind.ANSWER;
        break;
      default:
        kind = MetricFailedException.Kind.UNKNOWN;
        break;
    }
    return new MetricFailedException(kind, failure.getMessage());
  }

  /** Closes the connection, waiting briefly for calls in flight. */
  @Override
  public void close() {
    if (owned == null) {
      return;
    }
    owned.shutdown();
    try {
      if (!owned.awaitTermination(5, TimeUnit.SECONDS)) {
        owned.shutdownNow();
      }
    } catch (InterruptedException interrupted) {
      owned.shutdownNow();
      Thread.currentThread().interrupt();
    }
  }

  /** Builds a {@link MetricClient}. */
  public static final class Builder {
    private final String target;
    private Path trusted;
    private boolean plaintext;
    private String token;
    private Duration deadline = Duration.ofSeconds(90);

    private Builder(String target) {
      this.target = target;
    }

    /**
     * Trust the certificates in this PEM file instead of the system's. For a service whose
     * certificate comes from a private authority.
     */
    public Builder trust(Path certificates) {
      this.trusted = Objects.requireNonNull(certificates, "certificates");
      return this;
    }

    /**
     * No encryption. The service allows it on loopback only, where it also needs no token; it
     * is for a service on the same host.
     */
    public Builder plaintext() {
      this.plaintext = true;
      return this;
    }

    /** The service's token, sent as {@code authorization: Bearer}. */
    public Builder token(String token) {
      this.token = Objects.requireNonNull(token, "token").trim();
      return this;
    }

    /**
     * How long one call may take. A computation waits for an engine, which the service gives
     * sixty seconds unless its connection file says otherwise; the default here is ninety.
     */
    public Builder deadline(Duration deadline) {
      this.deadline = Objects.requireNonNull(deadline, "deadline");
      return this;
    }

    public MetricClient build() throws IOException {
      if (plaintext && token != null) {
        // A token over an unencrypted connection is a token given away.
        throw new IllegalStateException("A token is not sent over a plaintext connection");
      }
      ManagedChannel channel;
      if (plaintext) {
        channel = Grpc.newChannelBuilder(target, InsecureChannelCredentials.create()).build();
      } else if (trusted != null) {
        channel =
            Grpc.newChannelBuilder(
                    target,
                    TlsChannelCredentials.newBuilder().trustManager(trusted.toFile()).build())
                .build();
      } else {
        channel = Grpc.newChannelBuilder(target, TlsChannelCredentials.create()).build();
      }
      return new MetricClient(channel, channel, token, deadline);
    }

    /** For tests and for hosts that manage channels themselves; the channel is not closed. */
    public MetricClient over(Channel channel) {
      return new MetricClient(null, channel, token, deadline);
    }
  }

  private static final class Bearer implements ClientInterceptor {
    private final String header;

    Bearer(String token) {
      this.header = "Bearer " + token;
    }

    @Override
    public <RequestT, ResponseT> ClientCall<RequestT, ResponseT> interceptCall(
        MethodDescriptor<RequestT, ResponseT> method, CallOptions options, Channel next) {
      return new SimpleForwardingClientCall<RequestT, ResponseT>(next.newCall(method, options)) {
        @Override
        public void start(Listener<ResponseT> listener, Metadata headers) {
          headers.put(AUTHORIZATION, header);
          super.start(listener, headers);
        }
      };
    }
  }
}
