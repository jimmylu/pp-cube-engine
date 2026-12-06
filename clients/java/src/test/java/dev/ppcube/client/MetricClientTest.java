package dev.ppcube.client;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

import dev.ppcube.metric.v1.Answer;
import dev.ppcube.metric.v1.Cell;
import dev.ppcube.metric.v1.CheckResponse;
import dev.ppcube.metric.v1.Column;
import dev.ppcube.metric.v1.ColumnKind;
import dev.ppcube.metric.v1.ComputeResponse;
import dev.ppcube.metric.v1.Failure;
import dev.ppcube.metric.v1.FailureKind;
import dev.ppcube.metric.v1.GetMetricRequest;
import dev.ppcube.metric.v1.GetMetricResponse;
import dev.ppcube.metric.v1.ListMetricsRequest;
import dev.ppcube.metric.v1.ListMetricsResponse;
import dev.ppcube.metric.v1.MetricServiceGrpc;
import dev.ppcube.metric.v1.Metrics;
import dev.ppcube.metric.v1.Null;
import dev.ppcube.metric.v1.QueryRequest;
import dev.ppcube.metric.v1.Refusal;
import dev.ppcube.metric.v1.RefusalCode;
import dev.ppcube.metric.v1.Row;
import io.grpc.ManagedChannel;
import io.grpc.Metadata;
import io.grpc.Server;
import io.grpc.ServerCall;
import io.grpc.ServerCallHandler;
import io.grpc.ServerInterceptor;
import io.grpc.Status;
import io.grpc.StatusRuntimeException;
import io.grpc.inprocess.InProcessChannelBuilder;
import io.grpc.inprocess.InProcessServerBuilder;
import io.grpc.stub.StreamObserver;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

/** The metric client against a stand-in service: what it sends, and how it reads each answer. */
class MetricClientTest {
  private static final Metadata.Key<String> AUTHORIZATION =
      Metadata.Key.of("authorization", Metadata.ASCII_STRING_MARSHALLER);
  private static final String QUERY = "{\"metric\":\"paid_losses\",\"dimensions\":[\"loss_line\"]}";

  private final AtomicReference<QueryRequest> received = new AtomicReference<>();
  private final AtomicReference<String> authorization = new AtomicReference<>();
  private final AtomicReference<ComputeResponse> computed = new AtomicReference<>();
  private final AtomicReference<CheckResponse> checked = new AtomicReference<>();
  private Server server;
  private ManagedChannel channel;

  @BeforeEach
  void start() throws Exception {
    String name = InProcessServerBuilder.generateName();
    MetricServiceGrpc.MetricServiceImplBase service =
        new MetricServiceGrpc.MetricServiceImplBase() {
          @Override
          public void compute(QueryRequest request, StreamObserver<ComputeResponse> observer) {
            received.set(request);
            if (request.getRequestId().equals("busy")) {
              observer.onError(Status.RESOURCE_EXHAUSTED.asRuntimeException());
              return;
            }
            observer.onNext(computed.get());
            observer.onCompleted();
          }

          @Override
          public void check(QueryRequest request, StreamObserver<CheckResponse> observer) {
            received.set(request);
            observer.onNext(checked.get());
            observer.onCompleted();
          }

          @Override
          public void listMetrics(
              ListMetricsRequest request, StreamObserver<ListMetricsResponse> observer) {
            ListMetricsResponse.Builder response = ListMetricsResponse.newBuilder();
            if (request.getRelease().getVersion().equals("v9")) {
              response.setFailure(release("The release `claims/v9` has no model manifest"));
            } else {
              response.setMetrics(
                  Metrics.newBuilder()
                      .addMetrics(
                          dev.ppcube.metric.v1.MetricSummary.newBuilder()
                              .setId("paid_losses")
                              .setVersion(2)
                              .setName("Paid losses")
                              .setUnit("EUR")
                              .addImplementations("m_paid")
                              .addImplementations("m_paid_fast"))
                      .addMetrics(
                          dev.ppcube.metric.v1.MetricSummary.newBuilder()
                              .setId("paid_per_claim")
                              .setVersion(1)
                              .setName("Paid per claim")));
            }
            observer.onNext(response.build());
            observer.onCompleted();
          }

          @Override
          public void getMetric(
              GetMetricRequest request, StreamObserver<GetMetricResponse> observer) {
            GetMetricResponse.Builder response = GetMetricResponse.newBuilder();
            if (request.getMetric().equals("paid_losses")) {
              response.setMetricJson("{\"id\":\"paid_losses\",\"implementations\":[]}");
            } else {
              response.setRefusal(
                  Refusal.newBuilder()
                      .setCode(RefusalCode.REFUSAL_CODE_UNKNOWN_METRIC)
                      .setMessage("The release has no such business metric")
                      .setAt("metric"));
            }
            observer.onNext(response.build());
            observer.onCompleted();
          }
        };
    ServerInterceptor headers =
        new ServerInterceptor() {
          @Override
          public <RequestT, ResponseT> ServerCall.Listener<RequestT> interceptCall(
              ServerCall<RequestT, ResponseT> call,
              Metadata metadata,
              ServerCallHandler<RequestT, ResponseT> next) {
            authorization.set(metadata.get(AUTHORIZATION));
            return next.startCall(call, metadata);
          }
        };
    server =
        InProcessServerBuilder.forName(name)
            .directExecutor()
            .addService(service)
            .intercept(headers)
            .build()
            .start();
    channel = InProcessChannelBuilder.forName(name).directExecutor().build();
  }

  @AfterEach
  void stop() {
    channel.shutdownNow();
    server.shutdownNow();
  }

  private static Failure release(String message) {
    return Failure.newBuilder().setKind(FailureKind.FAILURE_KIND_RELEASE).setMessage(message).build();
  }

  private static Cell text(String value) {
    return Cell.newBuilder().setText(value).build();
  }

  private static Cell number(double value) {
    return Cell.newBuilder().setNumber(value).build();
  }

  private static final Cell NOTHING = Cell.newBuilder().setNull(Null.getDefaultInstance()).build();

  private MetricClient client() {
    return MetricClient.to("unused").over(channel);
  }

  private static MetricQuery query() {
    return MetricQuery.of("claims", "v1", QUERY).requestId("r-1").build();
  }

  @Test
  void anAnswerIsColumnsByIdRowsOfPlainValuesAndTheBasis() {
    computed.set(
        ComputeResponse.newBuilder()
            .setAnswer(
                Answer.newBuilder()
                    .addColumns(
                        Column.newBuilder().setId("loss_line").setKind(ColumnKind.COLUMN_KIND_DIMENSION))
                    .addColumns(
                        Column.newBuilder().setId("payment_date").setKind(ColumnKind.COLUMN_KIND_TIME))
                    .addColumns(
                        Column.newBuilder().setId("paid_losses").setKind(ColumnKind.COLUMN_KIND_METRIC))
                    .addColumns(Column.newBuilder().setId("later").setKindValue(99))
                    .addRows(
                        Row.newBuilder()
                            .addCells(text("MOTOR"))
                            .addCells(text("2026-01-01T00:00:00"))
                            .addCells(number(5450))
                            .addCells(Cell.newBuilder().setBoolean(true)))
                    .addRows(
                        Row.newBuilder()
                            .addCells(NOTHING)
                            .addCells(text("2026-02-01T00:00:00"))
                            .addCells(NOTHING)
                            .addCells(Cell.getDefaultInstance()))
                    .setBasisJson("{\"release\":{\"version\":\"v1\"}}"))
            .build());

    MetricAnswer answer = client().compute(query());

    // What the service was sent: the release by its two names, the query unchanged.
    assertEquals("claims", received.get().getRelease().getBusinessLine());
    assertEquals("v1", received.get().getRelease().getVersion());
    assertEquals(QUERY, received.get().getQueryJson());
    assertEquals("r-1", received.get().getRequestId());

    assertEquals(4, answer.columns().size());
    assertEquals("loss_line", answer.columns().get(0).id());
    assertEquals(MetricAnswer.Kind.DIMENSION, answer.columns().get(0).kind());
    assertEquals(MetricAnswer.Kind.TIME, answer.columns().get(1).kind());
    assertEquals(MetricAnswer.Kind.METRIC, answer.columns().get(2).kind());
    // A kind a newer service added is unknown, not an error.
    assertEquals(MetricAnswer.Kind.UNKNOWN, answer.columns().get(3).kind());
    assertEquals(Arrays.asList("MOTOR", "2026-01-01T00:00:00", 5450.0, true), answer.rows().get(0));
    // No value is null, whether the service said so or sent nothing.
    assertEquals(Arrays.asList(null, "2026-02-01T00:00:00", null, null), answer.rows().get(1));
    assertEquals("{\"release\":{\"version\":\"v1\"}}", answer.basisJson());
    assertThrows(UnsupportedOperationException.class, () -> answer.rows().clear());
    assertThrows(UnsupportedOperationException.class, () -> answer.rows().get(0).clear());
  }

  @Test
  void aRefusalSaysWhatIsWrongWhereAndWhyOfEachImplementation() {
    computed.set(
        ComputeResponse.newBuilder()
            .setRefusal(
                Refusal.newBuilder()
                    .setCode(RefusalCode.REFUSAL_CODE_NO_IMPLEMENTATION)
                    .setMessage("No implementation of `paid_losses` can answer the query")
                    .setConsideredJson("[{\"technical_metric\":\"m_paid\"}]"))
            .build());
    MetricRefusedException none = assertThrows(MetricRefusedException.class, () -> client().compute(query()));
    assertEquals(MetricRefusedException.Code.NO_IMPLEMENTATION, none.code());
    assertEquals("No implementation of `paid_losses` can answer the query", none.getMessage());
    assertNull(none.at());
    assertEquals("[{\"technical_metric\":\"m_paid\"}]", none.consideredJson());

    computed.set(
        ComputeResponse.newBuilder()
            .setRefusal(
                Refusal.newBuilder()
                    .setCode(RefusalCode.REFUSAL_CODE_UNKNOWN_DIMENSION)
                    .setMessage("No metric of the release can be asked by `x`")
                    .setAt("dimensions[0]"))
            .build());
    MetricRefusedException place = assertThrows(MetricRefusedException.class, () -> client().compute(query()));
    assertEquals(MetricRefusedException.Code.UNKNOWN_DIMENSION, place.code());
    assertEquals("dimensions[0]", place.at());
    assertNull(place.consideredJson());

    // Every code of the contract has its own; one a newer service added is still a refusal.
    List<RefusalCode> codes =
        Arrays.asList(
            RefusalCode.REFUSAL_CODE_INVALID_QUERY,
            RefusalCode.REFUSAL_CODE_UNKNOWN_METRIC,
            RefusalCode.REFUSAL_CODE_TIME_DIMENSION,
            RefusalCode.REFUSAL_CODE_UNKNOWN_IMPLEMENTATION);
    List<MetricRefusedException.Code> expected =
        Arrays.asList(
            MetricRefusedException.Code.INVALID_QUERY,
            MetricRefusedException.Code.UNKNOWN_METRIC,
            MetricRefusedException.Code.TIME_DIMENSION,
            MetricRefusedException.Code.UNKNOWN_IMPLEMENTATION);
    for (int index = 0; index < codes.size(); index++) {
      computed.set(
          ComputeResponse.newBuilder().setRefusal(Refusal.newBuilder().setCode(codes.get(index))).build());
      assertEquals(
          expected.get(index),
          assertThrows(MetricRefusedException.class, () -> client().compute(query())).code());
    }
    computed.set(ComputeResponse.newBuilder().setRefusal(Refusal.newBuilder().setCodeValue(99)).build());
    assertEquals(
        MetricRefusedException.Code.UNKNOWN,
        assertThrows(MetricRefusedException.class, () -> client().compute(query())).code());
  }

  @Test
  void aFailureNamesItsStepAndACallThatFailedKeepsItsStatus() {
    List<FailureKind> kinds =
        Arrays.asList(
            FailureKind.FAILURE_KIND_RELEASE,
            FailureKind.FAILURE_KIND_NO_CONNECTION,
            FailureKind.FAILURE_KIND_COMPILE,
            FailureKind.FAILURE_KIND_EXECUTE,
            FailureKind.FAILURE_KIND_ANSWER);
    List<MetricFailedException.Kind> expected =
        Arrays.asList(
            MetricFailedException.Kind.RELEASE,
            MetricFailedException.Kind.NO_CONNECTION,
            MetricFailedException.Kind.COMPILE,
            MetricFailedException.Kind.EXECUTE,
            MetricFailedException.Kind.ANSWER);
    for (int index = 0; index < kinds.size(); index++) {
      computed.set(
          ComputeResponse.newBuilder()
              .setFailure(Failure.newBuilder().setKind(kinds.get(index)).setMessage("the step"))
              .build());
      MetricFailedException failed =
          assertThrows(MetricFailedException.class, () -> client().compute(query()));
      assertEquals(expected.get(index), failed.kind());
      assertEquals("the step", failed.getMessage());
    }
    computed.set(ComputeResponse.newBuilder().setFailure(Failure.newBuilder().setKindValue(99)).build());
    assertEquals(
        MetricFailedException.Kind.UNKNOWN,
        assertThrows(MetricFailedException.class, () -> client().compute(query())).kind());

    // The call itself failing is gRPC's own exception, with its status.
    StatusRuntimeException busy =
        assertThrows(
            StatusRuntimeException.class,
            () -> client().compute(MetricQuery.of("claims", "v1", QUERY).requestId("busy").build()));
    assertEquals(Status.Code.RESOURCE_EXHAUSTED, busy.getStatus().getCode());
    // A service that answers with nothing is not taken for an empty answer.
    computed.set(ComputeResponse.getDefaultInstance());
    assertThrows(IllegalStateException.class, () -> client().compute(query()));
  }

  @Test
  void aCheckIsThePlanAndTheDefinitionsAreReadWithoutAQuery() {
    checked.set(CheckResponse.newBuilder().setPlanJson("{\"implementation\":{}}").build());
    assertEquals("{\"implementation\":{}}", client().check(query()));
    assertEquals(QUERY, received.get().getQueryJson());
    checked.set(
        CheckResponse.newBuilder()
            .setRefusal(Refusal.newBuilder().setCode(RefusalCode.REFUSAL_CODE_UNKNOWN_METRIC).setAt("metric"))
            .build());
    assertEquals(
        MetricRefusedException.Code.UNKNOWN_METRIC,
        assertThrows(MetricRefusedException.class, () -> client().check(query())).code());
    checked.set(CheckResponse.newBuilder().setFailure(release("not there")).build());
    assertEquals(
        MetricFailedException.Kind.RELEASE,
        assertThrows(MetricFailedException.class, () -> client().check(query())).kind());

    List<MetricSummary> metrics = client().metrics("claims", "v1");
    assertEquals(2, metrics.size());
    MetricSummary paid = metrics.get(0);
    assertEquals("paid_losses", paid.id());
    assertEquals(2, paid.version());
    assertEquals("Paid losses", paid.name());
    assertEquals("EUR", paid.unit());
    assertEquals(Arrays.asList("m_paid", "m_paid_fast"), paid.implementations());
    assertNull(metrics.get(1).unit());
    MetricFailedException missing =
        assertThrows(MetricFailedException.class, () -> client().metrics("claims", "v9"));
    assertEquals("The release `claims/v9` has no model manifest", missing.getMessage());

    assertEquals("{\"id\":\"paid_losses\",\"implementations\":[]}", client().metric("claims", "v1", "paid_losses"));
    MetricRefusedException unknown =
        assertThrows(MetricRefusedException.class, () -> client().metric("claims", "v1", "no_such"));
    assertEquals(MetricRefusedException.Code.UNKNOWN_METRIC, unknown.code());
    assertEquals("metric", unknown.at());
  }

  @Test
  void theTokenIsSentAsABearerAndNeverOverPlaintext() {
    checked.set(CheckResponse.newBuilder().setPlanJson("{}").build());
    client().check(query());
    assertNull(authorization.get());
    MetricClient.to("unused").token(" a-token-of-sixteen-or-more\n").over(channel).check(query());
    assertEquals("Bearer a-token-of-sixteen-or-more", authorization.get());
    assertThrows(
        IllegalStateException.class,
        () -> MetricClient.to("127.0.0.1:1").plaintext().token("a-token-of-sixteen-or-more").build());
  }
}
