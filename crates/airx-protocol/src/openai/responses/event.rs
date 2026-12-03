//! OpenAI Responses 流式事件。
//!
//! 未知事件保留为 `Unknown(Value)`：Provider 新增事件类型时不会导致解码失败。

use airx_core::json::Extensions;

use super::common::ReasoningSummary;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use super::response::{OutputContent, OutputItem, ResponsesResponse};

/// Responses 流事件。
#[derive(Debug, Clone, PartialEq)]
pub enum ResponsesEvent {
    /// `response.created`
    Created(CreatedEvent),
    /// `response.in_progress` / `response.queued`
    InProgress(CreatedEvent),
    /// `response.content_part.added`
    ContentPartAdded(ContentPartAdded),
    /// `response.content_part.done`
    ContentPartDone(ContentPartDone),
    /// `response.refusal.delta`
    RefusalDelta(RefusalDelta),
    /// `response.refusal.done`
    RefusalDone(RefusalDone),
    /// `response.reasoning_summary_text.delta`
    ReasoningSummaryTextDelta(ReasoningSummaryDelta),
    /// `response.reasoning_summary_text.done`
    ReasoningSummaryTextDone(ReasoningSummaryDone),
    /// `response.reasoning_text.delta`（原始 reasoning 文本）
    ReasoningTextDelta(ReasoningTextDelta),
    /// `response.reasoning_text.done`
    ReasoningTextDone(ReasoningTextDone),
    /// `response.reasoning_summary_part.added`
    ReasoningSummaryPartAdded(ReasoningSummaryPartAdded),
    /// `response.reasoning_summary_part.done`
    ReasoningSummaryPartDone(ReasoningSummaryPartDone),
    /// 服务端工具调用生命周期事件（web_search / file_search / code_interpreter / image_generation / mcp）。
    ServerToolCall(ServerToolCallEvent),
    /// `response.output_item.added`
    OutputItemAdded(OutputItemAdded),
    /// `response.output_item.done`
    OutputItemDone(OutputItemDone),
    /// `response.output_text.delta`
    OutputTextDelta(OutputTextDelta),
    /// `response.output_text.done`
    OutputTextDone(OutputTextDone),
    /// `response.function_call_arguments.delta`
    FunctionCallArgumentsDelta(ArgumentsDelta),
    /// `response.function_call_arguments.done`
    FunctionCallArgumentsDone(ArgumentsDone),
    /// `response.completed`
    Completed(CompletedEvent),
    /// `response.failed`
    Failed(FailedEvent),
    /// `response.incomplete`
    Incomplete(IncompleteEvent),
    /// `error`
    Error(ErrorEvent),
    /// 未识别事件。
    Unknown(Value),
}

impl<'de> Deserialize<'de> for ResponsesEvent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut value = Value::deserialize(deserializer)?;
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();

        macro_rules! parse {
            ($ty:ty, $variant:ident) => {{
                if let Value::Object(map) = &mut value {
                    map.remove("type");
                }
                return serde_json::from_value::<$ty>(value)
                    .map(Self::$variant)
                    .map_err(serde::de::Error::custom);
            }};
        }

        match kind.as_str() {
            "response.created" => parse!(CreatedEvent, Created),
            "response.in_progress" | "response.queued" => parse!(CreatedEvent, InProgress),
            "response.content_part.added" => parse!(ContentPartAdded, ContentPartAdded),
            "response.content_part.done" => parse!(ContentPartDone, ContentPartDone),
            "response.refusal.delta" => parse!(RefusalDelta, RefusalDelta),
            "response.refusal.done" => parse!(RefusalDone, RefusalDone),
            "response.reasoning_summary_text.delta" => {
                parse!(ReasoningSummaryDelta, ReasoningSummaryTextDelta)
            }
            "response.reasoning_summary_text.done" => {
                parse!(ReasoningSummaryDone, ReasoningSummaryTextDone)
            }
            "response.reasoning_text.delta" => parse!(ReasoningTextDelta, ReasoningTextDelta),
            "response.reasoning_text.done" => parse!(ReasoningTextDone, ReasoningTextDone),
            "response.reasoning_summary_part.added" => {
                parse!(ReasoningSummaryPartAdded, ReasoningSummaryPartAdded)
            }
            "response.reasoning_summary_part.done" => {
                parse!(ReasoningSummaryPartDone, ReasoningSummaryPartDone)
            }
            "response.output_item.added" => parse!(OutputItemAdded, OutputItemAdded),
            "response.output_item.done" => parse!(OutputItemDone, OutputItemDone),
            "response.output_text.delta" => parse!(OutputTextDelta, OutputTextDelta),
            "response.output_text.done" => parse!(OutputTextDone, OutputTextDone),
            "response.function_call_arguments.delta" => {
                parse!(ArgumentsDelta, FunctionCallArgumentsDelta)
            }
            "response.function_call_arguments.done" => {
                parse!(ArgumentsDone, FunctionCallArgumentsDone)
            }
            "response.completed" => parse!(CompletedEvent, Completed),
            "response.failed" => parse!(FailedEvent, Failed),
            "response.incomplete" => parse!(IncompleteEvent, Incomplete),
            "error" => parse!(ErrorEvent, Error),
            _ if is_server_tool_event(&kind) => {
                remove_type(&mut value);
                let mut event: ServerToolCallEvent =
                    serde_json::from_value(value).map_err(serde::de::Error::custom)?;
                event.kind = kind.clone();
                Ok(Self::ServerToolCall(event))
            }
            _ => Ok(Self::Unknown(value)),
        }
    }
}

fn is_server_tool_event(kind: &str) -> bool {
    kind.starts_with("response.")
        && (kind.contains("web_search_call.")
            || kind.contains("file_search_call.")
            || kind.contains("code_interpreter_call.")
            || kind.contains("image_generation_call.")
            || kind.contains("mcp_call.")
            || kind.contains("mcp_list_tools.")
            || kind.contains("mcp_approval_request."))
}

fn remove_type(value: &mut Value) {
    if let Value::Object(map) = value {
        map.remove("type");
    }
}

/// `response.content_part.added`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContentPartAdded {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 内容片段。
    pub part: OutputContent,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.content_part.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContentPartDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 内容片段。
    pub part: OutputContent,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.refusal.delta`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefusalDelta {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 拒答增量。
    pub delta: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.refusal.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefusalDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 完整拒答文本。
    pub refusal: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.reasoning_summary_text.delta`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasoningSummaryDelta {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 摘要序号。
    #[serde(default)]
    pub summary_index: u32,
    /// 文本增量。
    pub delta: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.reasoning_summary_text.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasoningSummaryDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 摘要序号。
    #[serde(default)]
    pub summary_index: u32,
    /// 完整摘要文本。
    pub text: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.reasoning_text.delta`。
///
/// 与 summary 不同，这是模型原始的 reasoning 文本（部分模型 / 网关返回）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasoningTextDelta {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 文本增量。
    pub delta: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.reasoning_text.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasoningTextDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 完整文本。
    pub text: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.reasoning_summary_part.added`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasoningSummaryPartAdded {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 摘要序号。
    #[serde(default)]
    pub summary_index: u32,
    /// 新增的片段。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<ReasoningSummary>,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.reasoning_summary_part.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasoningSummaryPartDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 摘要序号。
    #[serde(default)]
    pub summary_index: u32,
    /// 片段。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<ReasoningSummary>,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// 服务端工具调用生命周期事件。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerToolCallEvent {
    /// 事件类型（由解码器写入，不参与 JSON 字段）。
    #[serde(skip)]
    pub kind: String,
    /// item ID。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    /// 输出序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_index: Option<u32>,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.created`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatedEvent {
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 初始响应。
    pub response: ResponsesResponse,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.output_item.added`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputItemAdded {
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 输出序号。
    pub output_index: u32,
    /// 新增 item。
    pub item: OutputItem,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.output_item.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputItemDone {
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 输出序号。
    pub output_index: u32,
    /// 完成 item。
    pub item: OutputItem,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.output_text.delta`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputTextDelta {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 文本增量。
    pub delta: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.output_text.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputTextDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 内容序号。
    #[serde(default)]
    pub content_index: u32,
    /// 完整文本。
    pub text: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.function_call_arguments.delta`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArgumentsDelta {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 参数增量。
    pub delta: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.function_call_arguments.done`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArgumentsDone {
    /// item ID。
    pub item_id: String,
    /// 输出序号。
    pub output_index: u32,
    /// 完整参数。
    pub arguments: String,
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.completed`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletedEvent {
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 完整响应。
    pub response: ResponsesResponse,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.failed`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FailedEvent {
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 失败响应。
    pub response: ResponsesResponse,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `response.incomplete`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncompleteEvent {
    /// 序号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    /// 不完整响应。
    pub response: ResponsesResponse,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// `error`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorEvent {
    /// 错误码。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// 错误描述。
    pub message: String,
    /// 相关参数。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<Value>,
    /// 未识别的扩展字段。
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl Serialize for ResponsesEvent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (kind, value) = match self {
            Self::Created(event) => ("response.created", serde_json::to_value(event)),
            Self::InProgress(event) => ("response.in_progress", serde_json::to_value(event)),
            Self::ContentPartAdded(event) => {
                ("response.content_part.added", serde_json::to_value(event))
            }
            Self::ContentPartDone(event) => {
                ("response.content_part.done", serde_json::to_value(event))
            }
            Self::RefusalDelta(event) => ("response.refusal.delta", serde_json::to_value(event)),
            Self::RefusalDone(event) => ("response.refusal.done", serde_json::to_value(event)),
            Self::ReasoningSummaryTextDelta(event) => (
                "response.reasoning_summary_text.delta",
                serde_json::to_value(event),
            ),
            Self::ReasoningSummaryTextDone(event) => (
                "response.reasoning_summary_text.done",
                serde_json::to_value(event),
            ),
            Self::ReasoningTextDelta(event) => {
                ("response.reasoning_text.delta", serde_json::to_value(event))
            }
            Self::ReasoningTextDone(event) => {
                ("response.reasoning_text.done", serde_json::to_value(event))
            }
            Self::ReasoningSummaryPartAdded(event) => (
                "response.reasoning_summary_part.added",
                serde_json::to_value(event),
            ),
            Self::ReasoningSummaryPartDone(event) => (
                "response.reasoning_summary_part.done",
                serde_json::to_value(event),
            ),
            Self::ServerToolCall(event) => (event.kind.as_str(), serde_json::to_value(event)),
            Self::OutputItemAdded(event) => {
                ("response.output_item.added", serde_json::to_value(event))
            }
            Self::OutputItemDone(event) => {
                ("response.output_item.done", serde_json::to_value(event))
            }
            Self::OutputTextDelta(event) => {
                ("response.output_text.delta", serde_json::to_value(event))
            }
            Self::OutputTextDone(event) => {
                ("response.output_text.done", serde_json::to_value(event))
            }
            Self::FunctionCallArgumentsDelta(event) => (
                "response.function_call_arguments.delta",
                serde_json::to_value(event),
            ),
            Self::FunctionCallArgumentsDone(event) => (
                "response.function_call_arguments.done",
                serde_json::to_value(event),
            ),
            Self::Completed(event) => ("response.completed", serde_json::to_value(event)),
            Self::Failed(event) => ("response.failed", serde_json::to_value(event)),
            Self::Incomplete(event) => ("response.incomplete", serde_json::to_value(event)),
            Self::Error(event) => ("error", serde_json::to_value(event)),
            Self::Unknown(value) => return value.serialize(serializer),
        };
        let mut value = value.map_err(serde::ser::Error::custom)?;
        if let Value::Object(map) = &mut value {
            map.insert("type".to_owned(), Value::String(kind.to_owned()));
        }
        value.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typed_and_unknown_events_are_decoded() {
        let delta: ResponsesEvent = serde_json::from_value(json!({
            "type": "response.output_text.delta",
            "item_id": "item_1",
            "output_index": 0,
            "content_index": 0,
            "delta": "hello"
        }))
        .expect("delta");
        match delta {
            ResponsesEvent::OutputTextDelta(delta) => assert_eq!(delta.delta, "hello"),
            other => panic!("unexpected: {other:?}"),
        }

        let unknown: ResponsesEvent = serde_json::from_value(json!({
            "type": "response.future_event",
            "payload": {"x": 1}
        }))
        .expect("unknown");
        match unknown {
            ResponsesEvent::Unknown(value) => assert_eq!(value["payload"]["x"], 1),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn reasoning_events_are_typed() {
        let delta: ResponsesEvent = serde_json::from_value(json!({
            "type": "response.reasoning_text.delta",
            "item_id": "rs_1",
            "output_index": 0,
            "content_index": 0,
            "delta": "thinking"
        }))
        .expect("reasoning text delta");
        match delta {
            ResponsesEvent::ReasoningTextDelta(delta) => {
                assert_eq!(delta.delta, "thinking");
            }
            other => panic!("unexpected: {other:?}"),
        }

        let part: ResponsesEvent = serde_json::from_value(json!({
            "type": "response.reasoning_summary_part.added",
            "item_id": "rs_1",
            "output_index": 0,
            "summary_index": 0,
            "part": {"type": "summary_text", "text": ""}
        }))
        .expect("summary part added");
        match part {
            ResponsesEvent::ReasoningSummaryPartAdded(part) => {
                assert_eq!(part.summary_index, 0);
                assert!(part.part.is_some());
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn events_serialize_back_with_type_tag() {
        let event = ResponsesEvent::OutputTextDelta(OutputTextDelta {
            item_id: "item_1".to_owned(),
            output_index: 0,
            content_index: 0,
            delta: "hi".to_owned(),
            sequence_number: None,
            extensions: Extensions::new(),
        });
        let value = serde_json::to_value(&event).expect("serialize");
        assert_eq!(value["type"], "response.output_text.delta");
    }
}
