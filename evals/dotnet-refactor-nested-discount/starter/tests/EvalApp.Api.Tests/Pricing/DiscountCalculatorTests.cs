using EvalApp.Api.Pricing;

namespace EvalApp.Api.Tests.Pricing;

public sealed class DiscountCalculatorTests
{
    [Fact]
    public void Empty_cart_gets_no_discount() =>
        Assert.Equal(0m, DiscountCalculator.Calculate(0m, isMember: true, years: 9, hasCoupon: true));

    [Fact]
    public void Member_with_five_years_gets_fifteen_percent() =>
        Assert.Equal(30m, DiscountCalculator.Calculate(200m, isMember: true, years: 5, hasCoupon: false));

    [Fact]
    public void Member_with_two_years_gets_ten_percent() =>
        Assert.Equal(10m, DiscountCalculator.Calculate(100m, isMember: true, years: 2, hasCoupon: false));

    [Fact]
    public void New_member_gets_five_percent() =>
        Assert.Equal(5m, DiscountCalculator.Calculate(100m, isMember: true, years: 0, hasCoupon: false));

    [Fact]
    public void Member_with_five_years_and_small_coupon_gets_fifteen_percent_plus_five() =>
        Assert.Equal(20m, DiscountCalculator.Calculate(100m, isMember: true, years: 5, hasCoupon: true));

    [Fact]
    public void Large_member_discount_adds_a_smaller_coupon_bonus() =>
        Assert.Equal(62m, DiscountCalculator.Calculate(400m, isMember: true, years: 5, hasCoupon: true));

    [Fact]
    public void Non_member_coupon_depends_on_subtotal()
    {
        Assert.Equal(10m, DiscountCalculator.Calculate(150m, isMember: false, years: 0, hasCoupon: true));
        Assert.Equal(3m, DiscountCalculator.Calculate(50m, isMember: false, years: 0, hasCoupon: true));
    }

    [Fact]
    public void Non_member_without_coupon_gets_nothing() =>
        Assert.Equal(0m, DiscountCalculator.Calculate(500m, isMember: false, years: 3, hasCoupon: false));
}
