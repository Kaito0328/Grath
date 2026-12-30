use super::*;

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct StatSampleValue {
    pub data: Vec<f64>,
}
impl GrathDto for StatSampleValue {}
pub struct StatSampleApi;
impl GrathTypeApi for StatSampleApi {
    type Target = StatSampleValue;
    const TS_NAME: &'static str = "StatSample";
}
impl StatSampleApi {
    pub fn describe(
        value: StatSampleValue,
    ) -> std::result::Result<DescriptiveStatsDto, StatisticsError> {
        let data = value.data;
        if data.is_empty() {
            return Err(StatisticsError::EmptyInput);
        }
        let dto = DescriptiveStatsDto {
            mean: data.mean().unwrap_or(f64::NAN),
            median: data.median().unwrap_or(f64::NAN),
            variance: data.unbiased_variance().unwrap_or(f64::NAN),
            std_dev: data.unbiased_standard_deviation().unwrap_or(f64::NAN),
            skewness: data.skewness().unwrap_or(f64::NAN),
            kurtosis: data.kurtosis().unwrap_or(f64::NAN),
            range: data.range().unwrap_or(f64::NAN),
            q1: data.percentiles(25.0).unwrap_or(f64::NAN),
            q3: data.percentiles(75.0).unwrap_or(f64::NAN),
            iqr: data.iqr().unwrap_or(f64::NAN),
            n: data.len(),
        };
        Ok(dto)
    }

    pub fn one_sample_t_test(
        value: StatSampleValue,
        mu0: f64,
        tail: String,
        alpha: f64,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let data = value.data;
        let res = one_sample_t(&data, mu0, parse_tail(&tail), Some(alpha))?;
        Ok(TestResultDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct SamplePairValue {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
}
impl GrathDto for SamplePairValue {}
pub struct SamplePairApi;
impl GrathTypeApi for SamplePairApi {
    type Target = SamplePairValue;
    const TS_NAME: &'static str = "SamplePair";
}
impl SamplePairApi {
    pub fn two_sample_t_test(
        value: SamplePairValue,
        pooled: bool,
        tail: String,
        alpha: f64,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let x = value.x;
        let y = value.y;
        let t = parse_tail(&tail);
        let res = if pooled {
            two_sample_t_pooled(&x, &y, t, Some(alpha))?
        } else {
            two_sample_t_welch(&x, &y, t, Some(alpha))?
        };
        Ok(TestResultDto::from(res))
    }

    pub fn f_test(
        value: SamplePairValue,
        tail: String,
        alpha: f64,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let x = value.x;
        let y = value.y;
        let res = f_test_variance_ratio(&x, &y, parse_tail(&tail), Some(alpha))?;
        Ok(TestResultDto::from(res))
    }

    pub fn pearson_correlation(
        value: SamplePairValue,
        tail: String,
        alpha: f64,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let x = value.x;
        let y = value.y;
        let res = correlation_t_test(&x, &y, parse_tail(&tail), Some(alpha))?;
        Ok(TestResultDto::from(res))
    }

    pub fn mann_whitney_u(
        value: SamplePairValue,
        tail: String,
        continuity: bool,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let x = value.x;
        let y = value.y;
        let res = mann_whitney_u(&x, &y, parse_tail(&tail), continuity)?;
        Ok(TestResultDto::from(res))
    }

    pub fn wilcoxon_signed_rank(
        value: SamplePairValue,
        tail: String,
        continuity: bool,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let x = value.x;
        let y = value.y;
        let res = wilcoxon_signed_rank(&x, &y, parse_tail(&tail), continuity)?;
        Ok(TestResultDto::from(res))
    }

    pub fn simple_linear_regression(
        value: SamplePairValue,
    ) -> std::result::Result<RegressionResultDto, StatisticsError> {
        let x = value.x;
        let y = value.y;
        let res = simple_linear_regression(&x, &y)
            .map_err(|_e| StatisticsError::DomainError {
                what: "regression",
                details: "failed",
            })
            .map(RegressionResultDto::from)?;
        Ok(res)
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct SampleGroupsValue {
    pub groups: Vec<Vec<f64>>,
}
impl GrathDto for SampleGroupsValue {}
pub struct SampleGroupsApi;
impl GrathTypeApi for SampleGroupsApi {
    type Target = SampleGroupsValue;
    const TS_NAME: &'static str = "SampleGroups";
}
impl SampleGroupsApi {
    pub fn one_way_anova(
        value: SampleGroupsValue,
        tail: String,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let groups = value.groups;
        let refs: Vec<&[f64]> = groups.iter().map(|g| g.as_slice()).collect();
        let res = one_way_anova(&refs, parse_tail(&tail))?;
        Ok(TestResultDto::from(res))
    }

    pub fn kruskal_wallis(
        value: SampleGroupsValue,
        tail: String,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let groups = value.groups;
        let refs: Vec<&[f64]> = groups.iter().map(|g| g.as_slice()).collect();
        let res = kruskal_wallis(&refs, parse_tail(&tail))?;
        Ok(TestResultDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct CountTableValue {
    pub table: Vec<Vec<u64>>,
}
impl GrathDto for CountTableValue {}
pub struct CountTableApi;
impl GrathTypeApi for CountTableApi {
    type Target = CountTableValue;
    const TS_NAME: &'static str = "CountTable";
}
impl CountTableApi {
    pub fn chisq_independence(
        value: CountTableValue,
        tail: String,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let table = value.table;
        let refs: Vec<&[u64]> = table.iter().map(|r| r.as_slice()).collect();
        let res = chisq_independence(&refs, parse_tail(&tail))?;
        Ok(TestResultDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct GoodnessOfFitValue {
    pub obs: Vec<f64>,
    pub exp: Vec<f64>,
}
impl GrathDto for GoodnessOfFitValue {}
pub struct GoodnessOfFitApi;
impl GrathTypeApi for GoodnessOfFitApi {
    type Target = GoodnessOfFitValue;
    const TS_NAME: &'static str = "GoodnessOfFit";
}
impl GoodnessOfFitApi {
    pub fn chisq_gof(
        value: GoodnessOfFitValue,
        tail: String,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let obs = value.obs;
        let exp = value.exp;
        let res = chisq_gof(&obs, &exp, parse_tail(&tail))?;
        Ok(TestResultDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct ProportionValue {
    pub successes: u64,
    pub n: u64,
}
impl GrathDto for ProportionValue {}
pub struct ProportionApi;
impl GrathTypeApi for ProportionApi {
    type Target = ProportionValue;
    const TS_NAME: &'static str = "Proportion";
}
impl ProportionApi {
    pub fn z_test_proportion(
        value: ProportionValue,
        p0: f64,
        tail: String,
        alpha: f64,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let res = z_test_proportion(value.successes, value.n, p0, parse_tail(&tail), Some(alpha))?;
        Ok(TestResultDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct ProportionPairValue {
    pub x1: u64,
    pub n1: u64,
    pub x2: u64,
    pub n2: u64,
}
impl GrathDto for ProportionPairValue {}
pub struct ProportionPairApi;
impl GrathTypeApi for ProportionPairApi {
    type Target = ProportionPairValue;
    const TS_NAME: &'static str = "ProportionPair";
}
impl ProportionPairApi {
    pub fn z_test_two_proportions(
        value: ProportionPairValue,
        tail: String,
    ) -> std::result::Result<TestResultDto, StatisticsError> {
        let res = z_test_two_proportions(
            value.x1,
            value.n1,
            value.x2,
            value.n2,
            parse_tail(&tail),
            None,
        )?;
        Ok(TestResultDto::from(res))
    }
}
