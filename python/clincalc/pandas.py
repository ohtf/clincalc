# SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Pandas batch helpers for clincalc.

Install with the ``pandas`` extra:

    pip install clincalc[pandas]
"""
from __future__ import annotations

from typing import Any

from clincalc._clincalc import calculate


def _has_pandas() -> bool:
    try:
        import pandas  # noqa: F401
    except ImportError:
        return False
    return True


def batch(
    name: str,
    df: object,
    *,
    input_columns: dict[str, str] | None = None,
    locale: str | None = None,
) -> object:
    """Apply a calculator to every row of a pandas DataFrame.

    Parameters
    ----------
    name:
        Calculator machine name (e.g. ``"egfr"``).
    df:
        Input ``pandas.DataFrame`` with unique columns. Every selected cell
        must have a value. Use separate batches for different input fields.
    input_columns:
        Optional ``{calculator_field: df_column}`` mapping when the DataFrame
        column names differ from the calculator's field names. Use this when
        a DataFrame column is named differently from the Rust input schema.
        All mapped columns must exist. Unmapped columns are ignored.
    locale:
        BCP 47 language tag (e.g. ``"es"``) applied to every row. Defaults to
        English; calculators without a reviewed translation for the resolved
        locale fall back to English, reported per-row in ``working.content_locale``.

    Returns
    -------
    pandas.DataFrame
        One row per input row with columns derived from the calculation
        response: ``calculator``, ``result``, ``interpretation``, ``working``,
        ``reference``.

    Examples
    --------
    >>> import clincalc.pandas as cp
    >>> cp.batch("bmi", df)  # DataFrame with weight_kg / height_cm columns.
    >>> cp.batch("bmi", df, input_columns={"weight_kg": "weight", "height_cm": "height"})
    """
    if not _has_pandas():
        raise ImportError(
            "pandas batch helper requires pandas. Install it with: pip install clincalc[pandas]"
        )

    import pandas as pd

    if not isinstance(df, pd.DataFrame):
        raise TypeError(f"df must be a pandas.DataFrame, got {type(df).__name__}")
    if not df.columns.is_unique:
        raise ValueError("DataFrame column names must be unique")
    if df.empty:
        raise ValueError("df must contain at least one row and one column")

    mapping = input_columns if input_columns is not None else {k: k for k in df.columns}
    if not mapping:
        raise ValueError("input_columns must select at least one field")
    for field, column in mapping.items():
        if column not in df.columns:
            raise ValueError(f"missing column {column!r} for {field}")

    # Dropping a missing observation can select a different calculation,
    # e.g. the initial heparin bolus instead of an infusion adjustment.
    outputs: list[dict[str, Any]] = []
    for position, raw in enumerate(df.to_dict(orient="records")):
        input_row = {}
        for field, column in mapping.items():
            value = raw[column]
            if pd.api.types.is_scalar(value) and pd.isna(value):
                raise ValueError(f"row {position}: missing value for {field}")
            input_row[field] = value

        response = calculate(name, input_row, locale=locale)
        response["_input_index"] = position
        outputs.append(response)

    result_df = pd.json_normalize(outputs, sep=".")
    result_df = result_df.set_index("_input_index")
    result_df.index.name = None
    return result_df
