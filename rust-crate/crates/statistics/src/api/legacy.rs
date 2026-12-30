use super::*;

impl StatisticsApi {
    pub fn get_descriptive_stats(data_csv: String) -> Result<String> {
        to_json(&StatSampleApi::describe(StatSampleValue {
            data: parse_csv(&data_csv)?,
        })?)
    }

    // --- Hypothesis tests ---

    pub fn run_one_sample_t_test(
        data_csv: String,
        mu0: f64,
        tail: String,
        alpha: f64,
    ) -> Result<String> {
        to_json(&StatSampleApi::one_sample_t_test(
            StatSampleValue {
                data: parse_csv(&data_csv)?,
            },
            mu0,
            tail,
            alpha,
        )?)
    }

    pub fn run_two_sample_t_test(
        x_csv: String,
        y_csv: String,
        pooled: bool,
        tail: String,
        alpha: f64,
    ) -> Result<String> {
        to_json(&SamplePairApi::two_sample_t_test(
            SamplePairValue {
                x: parse_csv(&x_csv)?,
                y: parse_csv(&y_csv)?,
            },
            pooled,
            tail,
            alpha,
        )?)
    }

    pub fn run_one_way_anova(groups_csv: String, tail: String) -> Result<String> {
        to_json(&SampleGroupsApi::one_way_anova(
            SampleGroupsValue {
                groups: parse_groups(&groups_csv)?,
            },
            tail,
        )?)
    }

    pub fn run_chisq_independence(table_csv: String, tail: String) -> Result<String> {
        to_json(&CountTableApi::chisq_independence(
            CountTableValue {
                table: parse_table(&table_csv)?,
            },
            tail,
        )?)
    }

    pub fn run_chisq_gof(obs_csv: String, exp_csv: String, tail: String) -> Result<String> {
        to_json(&GoodnessOfFitApi::chisq_gof(
            GoodnessOfFitValue {
                obs: parse_csv(&obs_csv)?,
                exp: parse_csv(&exp_csv)?,
            },
            tail,
        )?)
    }

    pub fn run_f_test(x_csv: String, y_csv: String, tail: String, alpha: f64) -> Result<String> {
        to_json(&SamplePairApi::f_test(
            SamplePairValue {
                x: parse_csv(&x_csv)?,
                y: parse_csv(&y_csv)?,
            },
            tail,
            alpha,
        )?)
    }

    pub fn run_z_test_proportion(
        successes: u64,
        n: u64,
        p0: f64,
        tail: String,
        alpha: f64,
    ) -> Result<String> {
        to_json(&ProportionApi::z_test_proportion(
            ProportionValue { successes, n },
            p0,
            tail,
            alpha,
        )?)
    }

    pub fn run_z_test_two_proportions(
        x1: u64,
        n1: u64,
        x2: u64,
        n2: u64,
        tail: String,
    ) -> Result<String> {
        to_json(&ProportionPairApi::z_test_two_proportions(
            ProportionPairValue { x1, n1, x2, n2 },
            tail,
        )?)
    }

    pub fn run_pearson_correlation(
        x_csv: String,
        y_csv: String,
        tail: String,
        alpha: f64,
    ) -> Result<String> {
        to_json(&SamplePairApi::pearson_correlation(
            SamplePairValue {
                x: parse_csv(&x_csv)?,
                y: parse_csv(&y_csv)?,
            },
            tail,
            alpha,
        )?)
    }

    pub fn run_mann_whitney_u(
        x_csv: String,
        y_csv: String,
        tail: String,
        continuity: bool,
    ) -> Result<String> {
        to_json(&SamplePairApi::mann_whitney_u(
            SamplePairValue {
                x: parse_csv(&x_csv)?,
                y: parse_csv(&y_csv)?,
            },
            tail,
            continuity,
        )?)
    }

    pub fn run_kruskal_wallis(groups_csv: String, tail: String) -> Result<String> {
        to_json(&SampleGroupsApi::kruskal_wallis(
            SampleGroupsValue {
                groups: parse_groups(&groups_csv)?,
            },
            tail,
        )?)
    }

    pub fn run_wilcoxon_signed_rank(
        x_csv: String,
        y_csv: String,
        tail: String,
        continuity: bool,
    ) -> Result<String> {
        to_json(&SamplePairApi::wilcoxon_signed_rank(
            SamplePairValue {
                x: parse_csv(&x_csv)?,
                y: parse_csv(&y_csv)?,
            },
            tail,
            continuity,
        )?)
    }

    // --- Regression ---

    pub fn run_simple_linear_regression(x_csv: String, y_csv: String) -> Result<String> {
        to_json(&SamplePairApi::simple_linear_regression(SamplePairValue {
            x: parse_csv(&x_csv)?,
            y: parse_csv(&y_csv)?,
        })?)
    }
}
