import sys

import onnx
import onnxruntime
from onnxruntime.quantization import QuantType, quantize_dynamic

work = sys.argv[1]

finder = onnx.load(f"{work}/yunet.onnx")
_, _, height, width = finder.graph.input[0].type.tensor_type.shape.dim
height.dim_param, width.dim_param = "height", "width"
onnx.save(finder, f"{work}/finder.onnx")

model = onnx.load(f"{work}/sface.onnx")
known = {weight.name for weight in model.graph.initializer}
inputs = [entry for entry in model.graph.input if entry.name not in known]
del model.graph.input[:]
model.graph.input.extend(inputs)
model.ir_version = 8
onnx.save(model, f"{work}/clean.onnx")
options = onnxruntime.SessionOptions()
options.graph_optimization_level = onnxruntime.GraphOptimizationLevel.ORT_ENABLE_BASIC
options.optimized_model_filepath = f"{work}/plain.onnx"
onnxruntime.InferenceSession(f"{work}/clean.onnx", options, providers=["CPUExecutionProvider"])
quantize_dynamic(
    f"{work}/plain.onnx",
    f"{work}/knower.onnx",
    weight_type=QuantType.QInt8,
    op_types_to_quantize=["Conv", "MatMul"],
    per_channel=True,
    extra_options={"MatMulConstBOnly": True},
)
