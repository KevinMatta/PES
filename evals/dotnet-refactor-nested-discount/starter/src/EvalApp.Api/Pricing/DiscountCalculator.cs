namespace EvalApp.Api.Pricing;

public static class DiscountCalculator
{
    public static decimal Calculate(decimal subtotal, bool isMember, int years, bool hasCoupon)
    {
        decimal discount = 0;
        if (subtotal > 0)
        {
            if (isMember)
            {
                if (years >= 5)
                {
                    discount = subtotal * 0.15m;
                }
                else
                {
                    if (years >= 2)
                    {
                        discount = subtotal * 0.10m;
                    }
                    else
                    {
                        discount = subtotal * 0.05m;
                    }
                }

                if (hasCoupon)
                {
                    if (discount < 20)
                    {
                        discount += 5;
                    }
                    else
                    {
                        discount += 2;
                    }
                }
            }
            else
            {
                if (hasCoupon)
                {
                    if (subtotal > 100)
                    {
                        discount = 10;
                    }
                    else
                    {
                        discount = 3;
                    }
                }
            }
        }

        return discount;
    }
}
