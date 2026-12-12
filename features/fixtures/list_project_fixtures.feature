Feature: List the fixtures of a project
  People who may read a project see its fixtures, sorted by entity, then by name.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Alice created the private project "Shuttle"
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string; age: integer?"
    And the project "Rocket" has the domain entity "Order" with the properties "total: decimal; paid: boolean" and the associations "customer: one Customer as orders: many"
    And the domain entity "Customer" has the fixture "Grace" with the values "email = grace@example.com"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com; age = 36"
    And the domain entity "Order" has the fixture "First order" with the values "total = 12.50; paid = yes" and the links "customer = Ada"

  Scenario: The fixtures are listed by entity, then by name
    Given I am signed in as Alice
    When I want to list the project fixtures with:
      | project | Rocket |
    Then the answer lists:
      | name        | entity   | property values' property | association values' target fixture |
      | Ada         | Customer | email, age                | nothing                            |
      | Grace       | Customer | email                     | nothing                            |
      | First order | Order    | total, paid               | Ada                                |

  Scenario: The values are typed
    Given I am signed in as Alice
    When I want to list the project fixtures with:
      | project | Rocket |
    Then the answer lists:
      | name        | property values' string value | property values' integer value | property values' decimal value | property values' boolean value |
      | Ada         | ada@example.com, nothing      | nothing, 36                    | nothing, nothing               | nothing, nothing               |
      | Grace       | grace@example.com             | nothing                        | nothing                        | nothing                        |
      | First order | nothing, nothing              | nothing, nothing               | 12.50, nothing                 | nothing, yes                   |

  Scenario: Anyone may read the fixtures of a public project
    Given I am not signed in
    When I want to list the project fixtures with:
      | project | Rocket |
    Then the answer lists:
      | name        |
      | Ada         |
      | Grace       |
      | First order |

  Scenario: People who may not read the project
    Given I am signed in as Bob
    When I want to list the project fixtures with:
      | project | Shuttle |
    Then it fails because I am not allowed to read the project
